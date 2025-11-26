use std::path::Path;

pub fn get_file_name(path: &Path) -> &str {
    path.file_name()
        .expect("Unexpected failure to get path file name.")
        .to_str()
        .expect("Unexpected failure to convert path file name to &str.")
}
