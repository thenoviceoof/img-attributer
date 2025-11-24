use log::debug;
use std::collections::HashMap;
use std::path::{Path, PathBuf, absolute};

fn create_symlink(
    symlink_absolute: bool,
    source_filepath: &Path,
    source_directory: &Path,
    target_directory: &String,
) -> Result<(), std::io::Error> {
    let target_filepath = if symlink_absolute {
        absolute(&source_filepath).unwrap()
    } else {
        let mut buf = PathBuf::from("..");
        buf.push(&source_directory.file_name().unwrap());
        buf.push(&source_filepath.file_name().unwrap());
        buf
    };

    let mut symlink_filepath = absolute(&source_directory).unwrap();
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

pub fn create_symlinks(
    symlink_absolute: bool,
    file_model_map: &HashMap<PathBuf, String>,
    model_directory_map: &HashMap<String, String>,
    source_directory: &Path,
) -> Result<(), std::io::Error> {
    for (source_filepath, model) in file_model_map {
        let target_directory = model_directory_map
            .get(model)
            .expect("Model unexpectedly missing from the model->directory mapping!");
        create_symlink(
            symlink_absolute,
            &source_filepath,
            &source_directory,
            &target_directory,
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{File, read_link};
    use tempfile::TempDir;

    fn set_up_temp_files() -> (TempDir, TempDir, PathBuf) {
        let target_dir = TempDir::with_prefix("test-img-attr_")
            .expect("Unexpected failure to create temp target directory!");
        let source_dir = TempDir::with_prefix("test-img-attr_")
            .expect("Unexpected failure to create temp source directory!");
        let mut target_filepath = target_dir.path().to_path_buf();
        target_filepath.push("target_file.txt");
        File::create(&target_filepath).expect("Unexpected failure to create temp file!");
        (target_dir, source_dir, target_filepath)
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
        let (target_dir, source_dir, target_filepath) = set_up_temp_files();
        let file_model_map = HashMap::from([(target_filepath, "model_1".to_string())]);
        let model_directory_map =
            HashMap::from([("model_1".to_string(), get_tempdir_name(&source_dir))]);
        let source_directory = target_dir.path().to_path_buf();
        create_symlinks(
            /* symlink_absolute */ true,
            &file_model_map,
            &model_directory_map,
            &source_directory,
        )
        .expect("Unexpected failure to create symlinks!");

        let mut expected_path = target_dir.path().to_path_buf();
        expected_path.push("target_file.txt");
        let mut test_path = source_dir.path().to_path_buf();
        test_path.push("target_file.txt");
        assert_eq!(
            expected_path,
            read_link(test_path.as_path()).expect("Unexpected failure to read symlink.")
        );
    }

    #[test]
    fn test_create_symlinks_relative() {
        let (target_dir, source_dir, target_filepath) = set_up_temp_files();
        let file_model_map = HashMap::from([(target_filepath, "model_1".to_string())]);
        let model_directory_map =
            HashMap::from([("model_1".to_string(), get_tempdir_name(&source_dir))]);
        let source_directory = target_dir.path().to_path_buf();
        create_symlinks(
            /* symlink_absolute */ false,
            &file_model_map,
            &model_directory_map,
            &source_directory,
        )
        .expect("Unexpected failure to create symlinks!");

        let expected_path: PathBuf = [
            "..",
            get_tempdir_name(&target_dir).as_str(),
            "target_file.txt",
        ]
        .iter()
        .collect();
        let mut test_path = source_dir.path().to_path_buf();
        test_path.push("target_file.txt");
        assert_eq!(
            expected_path,
            read_link(test_path.as_path()).expect("Unexpected failure to read symlink.")
        );
    }
}
