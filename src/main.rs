use exif;
use log::{debug, error, info, warn};
use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use stderrlog;

fn main() {
    // TODO: use a proper command line library.
    // TODO: consume relative/absolute symlink switch.
    // TODO: consume verbosity switch.
    // Parse command line switches.
    let args: Vec<String> = env::args().collect();
    assert!(args.len() == 2);
    let directory = Path::new(&args[1]);

    // Initialize logging.
    stderrlog::new()
        .module(module_path!())
        .verbosity(2)
        .init()
        .unwrap();

    // Get all files.
    let filepaths = fs::read_dir(directory)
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
        let mut new_filepath = PathBuf::from(directory);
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
        let org_filepath = PathBuf::from(&filepath);

        // TODO: define/handle relative path behavior.
        let mut new_filepath = PathBuf::from(&directory);
        // Pop off the directory.
        assert_eq!(true, new_filepath.pop());
        new_filepath.push(&new_directory);
        new_filepath.push(&filepath.file_name().unwrap());
        debug!(
            "Symlink {} -> {}",
            org_filepath.display(),
            new_filepath.display()
        );

        match std::os::unix::fs::symlink(org_filepath, new_filepath) {
            Ok(_) => (),
            Err(error) => error!("Failure creating symlink: {error}"),
        };
    }
}
