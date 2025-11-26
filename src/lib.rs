use exif;
use log::{info, warn};
use std::collections::{HashMap, HashSet};
use std::fs::read_dir;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, absolute};

// Return whether the output symlinks should be absolute; otherwise
// they will be relative.
fn symlink_absolute_check(
    absolute_path_switch: bool,
    relative_path_switch: bool,
    original_directory: &Path,
) -> bool {
    // Make sure the absolute/relative pathing is xor.
    if absolute_path_switch && relative_path_switch {
        panic!("Both the relative and absolute path switches cannot be set.");
    } else if !absolute_path_switch && !relative_path_switch {
        warn!("Neither absolute/relative symlink pathing explicitly requested.");
        warn!(
            "Input path is {}, so the output will be as well.",
            if original_directory.is_absolute() {
                "absolute"
            } else {
                "relative"
            }
        );
        original_directory.is_absolute()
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

pub mod common;
mod directories;
mod symlinks;

pub fn attribute_images<R, W>(
    reader: R,
    writer: W,
    raw_original_directory: &Path,
    absolute_paths: bool,
    relative_paths: bool,
) -> Result<(), std::io::Error>
where
    R: BufRead,
    W: Write,
{
    let symlink_absolute =
        symlink_absolute_check(absolute_paths, relative_paths, &raw_original_directory);
    // Convert input directory to an absolute path. This way we can
    // safely pop off parents to get the paths to the sibling
    // directories.
    let original_directory = absolute(raw_original_directory)
        .expect("Unexpected failure to canonicalize input path to directory.");

    // Get all files.
    let filepaths = read_dir(&original_directory)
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
    let model_directory_map =
        directories::create_model_directories(reader, writer, &models, &original_directory)?;

    // Iterate through the files and create symlinks in the appropriate directory.
    info!("Creating symlinks...");
    symlinks::create_symlinks(
        symlink_absolute,
        &file_model_map,
        &model_directory_map,
        &original_directory,
    )?;

    Ok(())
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
