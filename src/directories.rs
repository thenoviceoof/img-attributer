use log::info;
use std::collections::{HashMap, HashSet};
use std::fs::create_dir;
use std::io::{BufRead, Write};
use std::path::Path;

use crate::error::IAError;

/*
 * An alternative appoarch is to have two separate functions, one to
 * fully populate the model-directory map and the other to create the
 * directories. This would be easier to test, but I believe it would
 * be a worse user experience; why don't we just create the
 * directories and find out if there's a conflict right away?
 */

/// Prompt the user for directory names, and create the directories.
pub fn create_model_directories<R, W>(
    mut reader: R,
    mut writer: W,
    models: &HashSet<String>,
    original_directory: &Path,
) -> Result<HashMap<String, String>, IAError>
where
    R: BufRead,
    W: Write,
{
    assert!(original_directory.is_absolute());
    let mut model_directory_map = HashMap::new();
    // Sort the models for deterministic behavior, for easier testing.
    let mut sorted_models = models.into_iter().collect::<Vec<_>>();
    sorted_models.sort();
    for model in sorted_models {
        write!(
            &mut writer,
            "Enter directory name to associate with {model}:\n"
        )?;
        let mut directory_string = String::new();
        reader.read_line(&mut directory_string)?;
        let new_directory = directory_string.trim().to_string();
        model_directory_map.insert(model.clone(), new_directory.clone());

        // Create the directory.
        let mut new_filepath = original_directory.to_path_buf();
        // Fail if there's no parent.
        if !new_filepath.pop() {
            return Err(IAError::PathTooShort);
        }
        new_filepath.push(&new_directory);
        create_dir(&new_filepath)?;
        info!("Created directory {}", &new_filepath.display());
    }
    Ok(model_directory_map)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    // The container directory is deleted when it goes out of scope,
    // so return it to keep it in scope.
    fn setup() -> (TempDir, TempDir) {
        let container_dir = TempDir::with_prefix("test-img-attr_cont_")
            .expect("Unexpected failure to create temp container directory!");
        let temp_dir = TempDir::new_in(container_dir.path())
            .expect("Unexpected failure to create temp directory!");
        (container_dir, temp_dir)
    }

    #[test]
    fn test_create_directory() {
        let (_container_dir, original_directory) = setup();
        let input = b"test_directory\n";
        let mut output = Vec::new();
        let models = HashSet::from(["Test Model".to_string()]);

        let actual_model_directories =
            create_model_directories(&input[..], &mut output, &models, original_directory.path())
                .expect("Creating directories unexpectedly failed.");

        // Check return value.
        assert_eq!(
            HashMap::from([("Test Model".to_string(), "test_directory".to_string())]),
            actual_model_directories
        );
        // Check stdout.
        assert_eq!(
            "Enter directory name to associate with Test Model:\n",
            String::from_utf8(output).expect("stdout is unexpectedly not UTF-8.")
        );
        // Check the directory exists.
        let mut new_directory = original_directory.path().to_path_buf();
        new_directory.pop();
        new_directory.push("test_directory");
        assert!(
            std::fs::exists(new_directory)
                .expect("Failed to query filesystem about directory status.")
        );
    }

    // TODO: explicitly check for this?
    #[test]
    fn test_create_directory_empty_input() {
        let (_container_dir, original_directory) = setup();
        let input = b"\n";
        let mut output = Vec::new();
        let models = HashSet::from(["Test Model".to_string()]);

        let result =
            create_model_directories(&input[..], &mut output, &models, original_directory.path());
        assert!(result.is_err());
        match result {
            Err(IAError::Io(err)) => assert!(err.to_string().contains("File exists")),
            _ => panic!("Unexpected error type!"),
        }
    }

    // TODO: explicitly check for this?
    #[test]
    fn test_create_directory_original_directory() {
        let (_container_dir, original_directory) = setup();
        let input = [
            original_directory
                .path()
                .file_name()
                .expect("Original directory file name unexpectedly not present.")
                .as_encoded_bytes(),
            b"\n",
        ]
        .concat();
        let mut output = Vec::new();
        let models = HashSet::from(["Test Model".to_string()]);

        let result =
            create_model_directories(&input[..], &mut output, &models, original_directory.path());
        assert!(result.is_err());
        match result {
            Err(IAError::Io(err)) => assert!(err.to_string().contains("File exists")),
            _ => panic!("Unexpected error type!"),
        }
    }

    // TODO: explicitly check for this?
    #[test]
    fn test_create_directory_two_same_directory() {
        let (_container_dir, original_directory) = setup();
        let input = b"test_directory\ntest_directory\n";
        let mut output = Vec::new();
        let models = HashSet::from(["Test Model 1".to_string(), "Test Model 2".to_string()]);

        let result =
            create_model_directories(&input[..], &mut output, &models, original_directory.path());
        assert!(result.is_err());
        match result {
            Err(IAError::Io(err)) => assert!(err.to_string().contains("File exists")),
            _ => panic!("Unexpected error type!"),
        }
    }
}
