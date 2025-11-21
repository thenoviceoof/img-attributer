use clap::Parser;
use exif;
use log::{debug, error, info, warn};
use std::fs;
use std::io;
use std::path::PathBuf;
use stderrlog;

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    /// Path to the image directory.
    path: std::path::PathBuf,
    /// Use absolute paths for the generated symlinks.
    #[arg(short, long, action, long_help)]
    absolute_paths: bool,
    /// Use relative paths for the generated symlinks.
    #[arg(short, long, action, long_help)]
    relative_paths: bool,
    /// Increase logging.
    #[arg(short, action = clap::ArgAction::Count)]
    verbosity: u8,
}

fn main() {
    // Parse args.
    let args = Cli::parse();
    let directory = args.path;

    // Initialize logging.
    stderrlog::new()
        .module(module_path!())
        .verbosity((args.verbosity + 1) as usize)
        .init()
        .unwrap();

    // Make sure the absolute/relative pathing is xor.
    let symlink_absolute = if args.relative_paths && args.absolute_paths {
        panic!("Both the relative and absolute path switches cannot be set.");
    } else if !args.relative_paths && !args.absolute_paths {
        warn!("Neither absolute/relative symlink pathing explicitly requested.");
        warn!(
            "Input path is {}, so the output will be as well.",
            if directory.is_absolute() {
                "absolute"
            } else {
                "relative"
            }
        );
        directory.is_absolute()
    } else {
        args.absolute_paths
    };

    // Get all files.
    let filepaths = fs::read_dir(&directory)
        .unwrap()
        .map(|res| res.map(|e| e.path()))
        .collect::<Result<Vec<_>, io::Error>>()
        .unwrap();
    info!("Reading {} files...", filepaths.len());

    // Create a map of filename to camera model.
    let mut file_model_map = std::collections::HashMap::new();
    let mut models = std::collections::HashSet::new();
    for filepath in filepaths {
        // Somewhat counterintuitively, the response from read_dir
        // includes the full path.
        let filepathbuf = PathBuf::from(&filepath);

        let file = match fs::File::open(&filepathbuf) {
            Ok(f) => f,
            Err(err) => {
                warn!("File {} not found: {err}", filepath.display());
                continue;
            }
        };
        let mut bufreader = std::io::BufReader::new(&file);
        let exifreader = exif::Reader::new();

        let exiftags = match exifreader.read_from_container(&mut bufreader) {
            Ok(e) => e,
            Err(err) => {
                warn!("No EXIF data found for {}: {err}", filepath.display());
                continue;
            }
        };

        let model = match exiftags.get_field(exif::Tag::Model, exif::In::PRIMARY) {
            Some(m) => m.display_value().to_string(),
            None => {
                warn!("No Model EXIF tag found for {}", filepath.display());
                continue;
            }
        };
        models.insert(model.clone());
        file_model_map.insert(filepathbuf, model);
    }

    info!("Found the following camera models:");
    for model in &models {
        info!("  - {model}");
    }

    // Ask the user to attribute each camera model to a directory name.
    let mut model_directory_map = std::collections::HashMap::new();
    for model in &models {
        println!("Enter directory name to associate with {model}:");
        let mut directory_string = String::new();
        std::io::stdin()
            .read_line(&mut directory_string)
            .expect("Invalid string entered!");
        let new_directory = directory_string.trim().to_string();
        model_directory_map.insert(model.clone(), new_directory.clone());

        // Create the directory.
        let mut new_filepath = std::path::absolute(&directory).unwrap();
        // Fail if there's no parent.
        assert_eq!(true, new_filepath.pop());
        new_filepath.push(&new_directory);
        match std::fs::create_dir(&new_filepath) {
            Ok(_) => (),
            Err(error) => error!("! Failure creating directory: {error}"),
        };
        info!("Created directory {}", &new_filepath.display());
    }

    // Iterate through the files and create softlinks in the appropriate directory.
    info!("Creating softlinks...");
    for (filepath, model) in file_model_map {
        let new_directory = model_directory_map.get(&model).unwrap();
        let org_filepath = if symlink_absolute {
            std::path::absolute(&filepath).unwrap()
        } else {
            let mut buf = PathBuf::from("..");
            buf.push(&directory.file_name().unwrap());
            buf.push(&filepath.file_name().unwrap());
            buf
        };

        let mut new_filepath = std::path::absolute(&directory).unwrap();
        // Pop off the current directory.
        assert_eq!(true, new_filepath.pop());
        new_filepath.push(&new_directory);
        new_filepath.push(&filepath.file_name().unwrap());
        debug!(
            "Symlink {} -> {}",
            new_filepath.display(),
            org_filepath.display()
        );

        match std::os::unix::fs::symlink(org_filepath, new_filepath) {
            Ok(_) => (),
            Err(error) => error!("Failure creating symlink: {error}"),
        };
    }
}
