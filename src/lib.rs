use exif;
use log::{info, warn};
use std::collections::{HashMap, HashSet};
use std::fs::read_dir;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, absolute};

pub mod error;

/// Read the camera model from an image file's EXIF data.
fn read_camera_model_from_image_file(filepath: &Path) -> Result<String, error::IAError> {
    let file = std::fs::File::open(&filepath)?;

    let mut bufreader = BufReader::new(&file);
    let exifreader = exif::Reader::new();

    let exiftags = exifreader.read_from_container(&mut bufreader)?;

    Ok(exiftags
        .get_field(exif::Tag::Model, exif::In::PRIMARY)
        .ok_or(error::IAError::MissingExifData)?
        .display_value()
        .to_string())
}

pub mod common;
mod directories;
mod symlinks;

/// Given a directory, read all the image files with EXIF data and
/// sort them by camera model into directories, but instead of moving
/// them, create symlinks to the original file.
pub fn attribute_images<R, W>(
    reader: R,
    writer: W,
    raw_original_directory: &Path,
    absolute_paths: bool,
) -> Result<(), error::IAError>
where
    R: BufRead,
    W: Write,
{
    // Convert input directory to an absolute path. This way we can
    // safely pop off parents to get the paths to the sibling
    // directories.
    let original_directory = absolute(raw_original_directory)?;

    // Get all files.
    let filepaths = read_dir(&original_directory)?
        .map(|res| res.map(|e| e.path()))
        .collect::<Result<Vec<_>, std::io::Error>>()?;
    info!("Reading {} files...", filepaths.len());

    // Create a map of filename to camera model.
    let mut file_model_map = HashMap::new();
    let mut models = HashSet::new();
    for filepath in filepaths {
        // Note: somewhat counterintuitively, the response from
        // `read_dir` includes the full path.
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
        absolute_paths,
        &file_model_map,
        &model_directory_map,
        &original_directory,
    )?;

    Ok(())
}
