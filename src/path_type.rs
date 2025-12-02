use clap::ValueEnum;
use log::warn;
use std::path::Path;

#[derive(ValueEnum, Clone)]
#[value(rename_all = "lower")]
pub enum PathOptions {
    /// Follow the input path style.
    Default,
    /// Symlink will point to an absolute path, like /this/.
    #[value(alias = "a")]
    Absolute,
    /// Symlink will point to a relative path, like ../this/.
    #[value(alias = "r")]
    Relative,
}

/// Return whether the output symlinks should use absolute or relative paths.
pub fn symlink_absolute_check(symlink_style: &PathOptions, original_directory: &Path) -> bool {
    match symlink_style {
        PathOptions::Absolute => true,
        PathOptions::Relative => false,
        PathOptions::Default => {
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
        }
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
            symlink_absolute_check(&PathOptions::Absolute, Path::new("/test/"))
        );
    }

    #[test]
    fn test_symlink_absolute_check_relative() {
        assert_eq!(
            false,
            symlink_absolute_check(&PathOptions::Relative, Path::new("/test/"))
        );
    }

    #[test]
    fn test_symlink_absolute_check_default_absolute() {
        assert_eq!(
            true,
            symlink_absolute_check(&PathOptions::Default, Path::new("/test/"))
        );
    }

    #[test]
    fn test_symlink_absolute_check_default_relative() {
        assert_eq!(
            false,
            symlink_absolute_check(&PathOptions::Default, Path::new("test/"))
        );
    }
}
