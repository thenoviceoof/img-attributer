use std::fs::{File, read_dir, read_link};
use std::path::{Path, PathBuf};
use tempfile::TempDir;

use img_attributer::attribute_images;

fn get_file_name(path: &Path) -> &str {
    path.file_name()
        .expect("Unexpected failure to get path file name.")
        .to_str()
        .expect("Unexpected failure to convert path file name to &str.")
}

// The container directory is deleted when it goes out of scope,
// so return it to keep it in scope.
fn setup() -> (TempDir, TempDir) {
    let container_dir = TempDir::with_prefix("test-img-attr_cont_")
        .expect("Unexpected failure to create temp container directory!");
    let temp_dir = TempDir::new_in(container_dir.path())
        .expect("Unexpected failure to create temp directory!");
    (container_dir, temp_dir)
}

fn copy_golden_image(temp_dir: &Path, filename: &str) {
    let mut src_pathbuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    src_pathbuf.extend(["tests", "data", filename]);
    let mut tgt_pathbuf = temp_dir.to_path_buf();
    tgt_pathbuf.push(filename);
    std::fs::copy(src_pathbuf, tgt_pathbuf).expect("Image copy failed!");
}

fn setup_images(temp_dir: &Path) {
    copy_golden_image(temp_dir, "test_1.jpg");
    copy_golden_image(temp_dir, "test_2.jpg");
}

#[test]
fn happy_path() {
    let (_container_directory, original_directory) = setup();
    setup_images(&original_directory.path());

    let input = b"test_directory_1\ntest_directory_2\n";
    let mut output = Vec::new();

    attribute_images(
        &input[..],
        &mut output,
        original_directory.path(),
        /* absolute_paths */ true,
    )
    .expect("Unexpected failure");

    // Check stdout.
    assert_eq!(
        String::from(concat!(
            "Enter directory name to associate with \"Camera Model 1\":\n",
            "Enter directory name to associate with \"Camera Model 2\":\n"
        )),
        String::from_utf8(output).expect("stdout contains non-utf8.")
    );
    // Check directories.
    let mut link_directory_1 = original_directory.path().to_path_buf();
    link_directory_1.pop();
    link_directory_1.push("test_directory_1");
    assert!(
        std::fs::exists(&link_directory_1)
            .expect("Failed to query filesystem about directory (#1) status.")
    );
    let mut link_directory_2 = original_directory.path().to_path_buf();
    link_directory_2.pop();
    link_directory_2.push("test_directory_2");
    assert!(
        std::fs::exists(&link_directory_2)
            .expect("Failed to query filesystem about directory (#2) status.")
    );
    // Check symlinks (absolute).
    let mut expected_path_1 = original_directory.path().to_path_buf();
    expected_path_1.push("test_1.jpg");
    let mut test_path_1 = link_directory_1.clone();
    test_path_1.push("test_1.jpg");
    assert_eq!(
        expected_path_1,
        read_link(test_path_1.as_path()).expect("Unexpected failure to read symlink #1.")
    );
    let mut expected_path_2 = original_directory.path().to_path_buf();
    expected_path_2.push("test_2.jpg");
    let mut test_path_2 = link_directory_2.clone();
    test_path_2.push("test_2.jpg");
    assert_eq!(
        expected_path_2,
        read_link(test_path_2.as_path()).expect("Unexpected failure to read symlink #2.")
    );
}

#[test]
fn input_path_cwd() {
    let (_container_directory, original_directory) = setup();
    setup_images(&original_directory.path());

    let input = b"test_directory_1\ntest_directory_2\n";
    let mut output = Vec::new();

    // Switch cwd to the original directory. Also exercises the relative path logic.
    std::env::set_current_dir(&original_directory.path())
        .expect("Changing working directories unexpectedly failed!");

    attribute_images(
        &input[..],
        &mut output,
        // Point to the cwd.
        Path::new("."),
        /* absolute_paths */ false,
    )
    .expect("Unexpected failure");

    // Check stdout.
    assert_eq!(
        String::from(concat!(
            "Enter directory name to associate with \"Camera Model 1\":\n",
            "Enter directory name to associate with \"Camera Model 2\":\n"
        )),
        String::from_utf8(output).expect("stdout contains non-utf8.")
    );
    // Check directories.
    let mut link_directory_1 = original_directory.path().to_path_buf();
    link_directory_1.pop();
    link_directory_1.push("test_directory_1");
    assert!(
        std::fs::exists(&link_directory_1)
            .expect("Failed to query filesystem about directory (#1) status.")
    );
    let mut link_directory_2 = original_directory.path().to_path_buf();
    link_directory_2.pop();
    link_directory_2.push("test_directory_2");
    assert!(
        std::fs::exists(&link_directory_2)
            .expect("Failed to query filesystem about directory (#2) status.")
    );
    // Check symlinks (absolute).
    let expected_path_1: PathBuf = [
        "..",
        get_file_name(&original_directory.path()),
        "test_1.jpg",
    ]
    .iter()
    .collect();
    let mut test_path_1 = link_directory_1.clone();
    test_path_1.push("test_1.jpg");
    assert_eq!(
        expected_path_1,
        read_link(test_path_1.as_path()).expect("Unexpected failure to read symlink #1.")
    );
    let expected_path_2: PathBuf = [
        "..",
        get_file_name(&original_directory.path()),
        "test_2.jpg",
    ]
    .iter()
    .collect();
    let mut test_path_2 = link_directory_2.clone();
    test_path_2.push("test_2.jpg");
    assert_eq!(
        expected_path_2,
        read_link(test_path_2.as_path()).expect("Unexpected failure to read symlink #2.")
    );
}

#[test]
fn no_exif() {
    let (container_directory, original_directory) = setup();

    // Create a file without any exif data.
    let original_filepath = original_directory
        .path()
        .to_path_buf()
        .join("test_file.txt");
    File::create(&original_filepath).expect("Unexpected failure to create test text file!");

    let input = b"";
    let mut output = Vec::new();
    attribute_images(
        &input[..],
        &mut output,
        original_directory.path(),
        /* absolute_paths */ true,
    )
    .expect("Unexpected failure");

    // Check stdout.
    assert_eq!(
        String::from(""),
        String::from_utf8(output).expect("stdout contains non-utf8.")
    );
    // Check there are no other directories.
    let directory_contents = read_dir(container_directory.path())
        .expect("Unexpectedly unable to read container directory!")
        .map(|res| res.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, std::io::Error>>()
        .expect("Unexpectedly unable to process directory contents!");
    assert_eq!(1, directory_contents.len());
    assert_eq!(original_directory.path(), directory_contents[0]);
}
