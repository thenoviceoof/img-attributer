use log::warn;
use std::path::Path;

// TODO: switch path to Result.
/// Return whether the output symlinks should use absolute or relative paths.
pub fn symlink_absolute_check(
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
                /* relative */ false,
                Path::new("test/")
            )
        );
    }
}
