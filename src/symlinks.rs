use log::debug;
use std::collections::HashMap;
use std::path::{Path, PathBuf, absolute};

use crate::error::IAError;

/// Create a symlink in the `link_directory_name`, which is located
/// next to the `original_directory`, pointing to the
/// `original_filepath` (either absolutely or relatively).
fn create_symlink(
    symlink_absolute: bool,
    original_filepath: &Path,
    original_directory: &Path,
    link_directory_name: &str,
) -> Result<(), IAError> {
    assert!(original_directory.is_absolute());
    let link_target_filepath: PathBuf = if symlink_absolute {
        absolute(original_filepath)?
    } else {
        [
            "..",
            original_directory
                .file_name()
                .ok_or(IAError::MissingPathFileName)?
                .to_str()
                .ok_or(IAError::PathFileNameNotValidUnicode)?,
            original_filepath
                .file_name()
                .ok_or(IAError::MissingPathFileName)?
                .to_str()
                .ok_or(IAError::PathFileNameNotValidUnicode)?,
        ]
        .iter()
        .collect()
    };

    let mut link_filepath = original_directory.to_path_buf();
    // Pop off the current directory.
    if !link_filepath.pop() {
        return Err(IAError::PathTooShort);
    }
    link_filepath.push(&link_directory_name);
    link_filepath.push(
        &original_filepath
            .file_name()
            .ok_or(IAError::MissingImageFileName)?,
    );
    debug!(
        "Symlink {} -> {}",
        link_filepath.display(),
        original_filepath.display()
    );

    std::os::unix::fs::symlink(link_target_filepath, link_filepath)?;
    Ok(())
}

/// Create symlinks pointing to each applicable file in
/// `original_directory`, with the links located in sibling
/// directories.
pub fn create_symlinks(
    symlink_absolute: bool,
    file_model_map: &HashMap<PathBuf, String>,
    model_directory_map: &HashMap<String, String>,
    original_directory: &Path,
) -> Result<(), IAError> {
    for (original_filepath, model) in file_model_map {
        let link_directory_name = model_directory_map
            .get(model)
            .ok_or(IAError::MissingCameraModelFromMap)?;
        create_symlink(
            symlink_absolute,
            &original_filepath,
            &original_directory,
            link_directory_name,
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{File, read_link};
    use tempfile::TempDir;

    fn get_file_name(path: &Path) -> &str {
        path.file_name()
            .expect("Unexpected failure to get path file name.")
            .to_str()
            .expect("Unexpected failure to convert path file name to &str.")
    }

    fn set_up_temp_files() -> (TempDir, PathBuf, TempDir) {
        let original_dir = TempDir::with_prefix("test-img-attr_org_")
            .expect("Unexpected failure to create temp original directory!");
        let link_dir = TempDir::with_prefix("test-img-attr_lnk_")
            .expect("Unexpected failure to create temp link directory!");
        let mut original_filepath = original_dir.path().to_path_buf();
        original_filepath.push("target_file.txt");
        File::create(&original_filepath).expect("Unexpected failure to create temp file!");
        (original_dir, original_filepath, link_dir)
    }

    #[test]
    fn test_create_symlinks_absolute() {
        let (original_dir, original_filepath, link_dir) = set_up_temp_files();
        let file_model_map = HashMap::from([(original_filepath, "model_1".to_string())]);
        let model_directory_map = HashMap::from([(
            "model_1".to_string(),
            String::from(get_file_name(&link_dir.path())),
        )]);
        let source_directory = original_dir.path().to_path_buf();
        create_symlinks(
            /* symlink_absolute */ true,
            &file_model_map,
            &model_directory_map,
            &source_directory,
        )
        .expect("Unexpected failure to create symlinks!");

        let mut expected_path = original_dir.path().to_path_buf();
        expected_path.push("target_file.txt");
        let mut test_path = link_dir.path().to_path_buf();
        test_path.push("target_file.txt");
        assert_eq!(
            expected_path,
            read_link(test_path.as_path()).expect("Unexpected failure to read symlink.")
        );
    }

    #[test]
    fn test_create_symlinks_relative() {
        let (original_dir, original_filepath, link_dir) = set_up_temp_files();
        let file_model_map = HashMap::from([(original_filepath, "model_1".to_string())]);
        let model_directory_map = HashMap::from([(
            "model_1".to_string(),
            String::from(get_file_name(&link_dir.path())),
        )]);
        let source_directory = original_dir.path().to_path_buf();
        create_symlinks(
            /* symlink_absolute */ false,
            &file_model_map,
            &model_directory_map,
            &source_directory,
        )
        .expect("Unexpected failure to create symlinks!");

        let expected_path: PathBuf = ["..", get_file_name(&original_dir.path()), "target_file.txt"]
            .iter()
            .collect();
        let mut test_path = link_dir.path().to_path_buf();
        test_path.push("target_file.txt");
        assert_eq!(
            expected_path,
            read_link(test_path.as_path()).expect("Unexpected failure to read symlink.")
        );
    }
}
