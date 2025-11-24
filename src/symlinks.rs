use log::debug;
use std::collections::HashMap;
use std::path::{Path, PathBuf, absolute};

fn create_symlink(
    symlink_absolute: bool,
    original_filepath: &Path,
    original_directory: &Path,
    link_directory: &String,
) -> Result<(), std::io::Error> {
    let link_target_filepath: PathBuf = if symlink_absolute {
        absolute(&original_filepath).expect("Unexpected failure to canonicalize filepath.")
    } else {
        let mut buf = PathBuf::from("..");
        buf.push(
            &original_directory
                .file_name()
                .expect("Unexpected failure to get directory name from path."),
        );
        buf.push(
            &original_filepath
                .file_name()
                .expect("Unexpected failure to get file name from path."),
        );
        buf
    };

    let mut link_filepath = absolute(&original_directory).unwrap();
    // Pop off the current directory.
    assert_eq!(true, link_filepath.pop());
    link_filepath.push(&link_directory);
    link_filepath.push(&original_filepath.file_name().unwrap());
    debug!(
        "Symlink {} -> {}",
        link_filepath.display(),
        original_filepath.display()
    );

    std::os::unix::fs::symlink(link_target_filepath, link_filepath)?;
    Ok(())
}

pub fn create_symlinks(
    symlink_absolute: bool,
    file_model_map: &HashMap<PathBuf, String>,
    model_directory_map: &HashMap<String, String>,
    original_directory: &Path,
) -> Result<(), std::io::Error> {
    for (original_filepath, model) in file_model_map {
        let link_directory = model_directory_map
            .get(model)
            .expect("Model unexpectedly missing from the model->directory mapping!");
        create_symlink(
            symlink_absolute,
            &original_filepath,
            &original_directory,
            &link_directory,
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{File, read_link};
    use tempfile::TempDir;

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

    fn get_tempdir_name(tmp_dir: &TempDir) -> String {
        String::from(
            tmp_dir
                .path()
                .file_name()
                .expect("Unexpected failure to get tempdir file name.")
                .to_str()
                .expect("Unexpected failure to convert tempdir file name to &str."),
        )
    }

    #[test]
    fn test_create_symlinks_absolute() {
        let (original_dir, original_filepath, link_dir) = set_up_temp_files();
        let file_model_map = HashMap::from([(original_filepath, "model_1".to_string())]);
        let model_directory_map =
            HashMap::from([("model_1".to_string(), get_tempdir_name(&link_dir))]);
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
        let model_directory_map =
            HashMap::from([("model_1".to_string(), get_tempdir_name(&link_dir))]);
        let source_directory = original_dir.path().to_path_buf();
        create_symlinks(
            /* symlink_absolute */ false,
            &file_model_map,
            &model_directory_map,
            &source_directory,
        )
        .expect("Unexpected failure to create symlinks!");

        let expected_path: PathBuf = [
            "..",
            get_tempdir_name(&original_dir).as_str(),
            "target_file.txt",
        ]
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
