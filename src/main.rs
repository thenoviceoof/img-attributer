use clap::Parser;
use exif;
use log::{debug, info, warn};
use std::collections::{HashMap, HashSet};
use std::fs::{create_dir, read_dir};
use std::io::{BufReader, stdin};
use std::path::{Path, PathBuf};
use stderrlog;

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    /// Path to the image directory.
    path: PathBuf,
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

// Return whether the output symlinks should be absolute; otherwise
// they will be relative.
fn symlink_absolute_check(
    absolute_path_switch: bool,
    relative_path_switch: bool,
    source_directory: &Path,
) -> bool {
    // Make sure the absolute/relative pathing is xor.
    if absolute_path_switch && relative_path_switch {
        panic!("Both the relative and absolute path switches cannot be set.");
    } else if !absolute_path_switch && !relative_path_switch {
        warn!("Neither absolute/relative symlink pathing explicitly requested.");
        warn!(
            "Input path is {}, so the output will be as well.",
            if source_directory.is_absolute() {
                "absolute"
            } else {
                "relative"
            }
        );
        source_directory.is_absolute()
    } else {
        absolute_path_switch
    }
}

// Read the camera model from an image file.
fn read_camera_model_from_image_file(
    filepath: &Path,
) -> Result<String, Box<dyn std::error::Error>> {
    let file = std::fs::File::open(&filepath)?;

    let mut bufreader = BufReader::new(&file);
    let exifreader = exif::Reader::new();

    let exiftags = exifreader.read_from_container(&mut bufreader)?;

    Ok(exiftags
        .get_field(exif::Tag::Model, exif::In::PRIMARY)
        .ok_or("No Camera Model EXIF tag found")?
        .display_value()
        .to_string())
}

// Prompt the user for directory names, and create the directories.
fn create_model_directories(
    models: &HashSet<String>,
    source_directory: &Path,
) -> Result<HashMap<String, String>, std::io::Error> {
    // It is possible to
    let mut model_directory_map = HashMap::new();
    for model in models {
        println!("Enter directory name to associate with {model}:");
        let mut directory_string = String::new();
        stdin()
            .read_line(&mut directory_string)
            .expect("Invalid string entered!");
        let new_directory = directory_string.trim().to_string();
        model_directory_map.insert(model.clone(), new_directory.clone());

        // Create the directory.
        let mut new_filepath = std::path::absolute(&source_directory).unwrap();
        // Fail if there's no parent.
        if !new_filepath.pop() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::Other,
                "Are we at the root? No parent found.",
            ));
        }
        new_filepath.push(&new_directory);
        create_dir(&new_filepath)?;
        info!("Created directory {}", &new_filepath.display());
    }
    Ok(model_directory_map)
}

fn create_softlink(
    symlink_absolute: bool,
    source_filepath: &Path,
    source_directory: &Path,
    target_directory: &String,
) -> Result<(), std::io::Error> {
    let target_filepath = if symlink_absolute {
        std::path::absolute(&source_filepath).unwrap()
    } else {
        let mut buf = PathBuf::from("..");
        buf.push(&source_directory.file_name().unwrap());
        buf.push(&source_filepath.file_name().unwrap());
        buf
    };

    let mut symlink_filepath = std::path::absolute(&source_directory).unwrap();
    // Pop off the current directory.
    assert_eq!(true, symlink_filepath.pop());
    symlink_filepath.push(&target_directory);
    symlink_filepath.push(&source_filepath.file_name().unwrap());
    debug!(
        "Symlink {} -> {}",
        symlink_filepath.display(),
        target_filepath.display()
    );

    std::os::unix::fs::symlink(target_filepath, symlink_filepath)?;
    Ok(())
}

fn create_softlinks(
    symlink_absolute: bool,
    file_model_map: &HashMap<PathBuf, String>,
    model_directory_map: &HashMap<String, String>,
    source_directory: &Path,
) -> Result<(), std::io::Error> {
    for (source_filepath, model) in file_model_map {
        let target_directory = model_directory_map.get(model).unwrap();
        create_softlink(
            symlink_absolute,
            &source_filepath,
            &source_directory,
            &target_directory,
        )?;
    }
    Ok(())
}

fn main() {
    // Parse args.
    let args = Cli::parse();
    let source_directory = args.path;

    // Initialize logging.
    stderrlog::new()
        .module(module_path!())
        .verbosity((args.verbosity + 1) as usize)
        .init()
        .unwrap();

    let symlink_absolute =
        symlink_absolute_check(args.absolute_paths, args.relative_paths, &source_directory);

    // Get all files.
    let filepaths = read_dir(&source_directory)
        .unwrap()
        .map(|res| res.map(|e| e.path()))
        .collect::<Result<Vec<_>, std::io::Error>>()
        .unwrap();
    info!("Reading {} files...", filepaths.len());

    // Create a map of filename to camera model.
    let mut file_model_map = HashMap::new();
    let mut models = HashSet::new();
    for filepath in filepaths {
        // Somewhat counterintuitively, the response from read_dir
        // includes the full path.
        let camera_model = match read_camera_model_from_image_file(&filepath) {
            Ok(model) => model,
            Err(err) => {
                warn!("Failed to process file {}: {err}", filepath.display());
                continue;
            }
        };

        models.insert(camera_model.clone());
        file_model_map.insert(filepath.clone(), camera_model);
    }

    info!("Found the following camera models:");
    for model in &models {
        info!("  - {model}");
    }

    // Ask the user to attribute each camera model to a directory name.
    let model_directory_map = match create_model_directories(&models, &source_directory) {
        Ok(map) => map,
        Err(err) => {
            panic!("Failed to create a directory: {err}");
        }
    };

    // Iterate through the files and create softlinks in the appropriate directory.
    info!("Creating softlinks...");
    match create_softlinks(
        symlink_absolute,
        &file_model_map,
        &model_directory_map,
        &source_directory,
    ) {
        Ok(_) => (),
        Err(err) => panic!("Failed to create symlink: {err}"),
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn test_symlink_absolute_check_absolute() {
        assert_eq!(
            true,
            symlink_absolute_check(
                /* absolute */ true,
                /* relative */ false,
                Path::new("/test/")
            )
        );
    }

    #[test]
    fn test_symlink_absolute_check_relative() {
        assert_eq!(
            false,
            symlink_absolute_check(
                /* absolute */ false,
                /* relative */ true,
                Path::new("/test/")
            )
        );
    }

    #[test]
    #[should_panic]
    fn test_symlink_absolute_check_conflict() {
        symlink_absolute_check(
            /* absolute */ true,
            /* relative */ true,
            Path::new("/test/"),
        );
    }

    #[test]
    fn test_symlink_absolute_check_default_absolute() {
        assert_eq!(
            true,
            symlink_absolute_check(
                /* absolute */ false,
                /* relative */ false,
                Path::new("/test/")
            )
        );
    }

    #[test]
    fn test_symlink_absolute_check_default_relative() {
        assert_eq!(
            false,
            symlink_absolute_check(
                /* absolute */ false,
                /* relative */ true,
                Path::new("test/")
            )
        );
    }
}
