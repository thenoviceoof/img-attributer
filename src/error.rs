#[derive(Debug)]
pub enum IAError {
    Io(std::io::Error),
    Exif(exif::Error),
    MissingExifData,
    MissingCameraModelFromMap,
    MissingImageFileName,
    PathTooShort,
}

impl std::fmt::Display for IAError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match *self {
            IAError::Io(ref err) => err.fmt(f),
            IAError::Exif(ref err) => err.fmt(f),
            IAError::MissingExifData => write!(f, "file is missing an EXIF data block"),
            IAError::MissingCameraModelFromMap => write!(
                f,
                "photo camera model is missing from map built using this photo, highly unexpected!"
            ),
            IAError::MissingImageFileName => write!(
                f,
                "path to an image file is missing a file name, highly unexpected!"
            ),
            IAError::PathTooShort => write!(
                f,
                "cannot pop out to the target directory's parent, are we at the root?"
            ),
        }
    }
}

impl std::error::Error for IAError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match *self {
            // Forward the source to any wrapped errors.
            IAError::Io(ref e) => Some(e),
            IAError::Exif(ref e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::io::Error> for IAError {
    fn from(err: std::io::Error) -> IAError {
        IAError::Io(err)
    }
}

impl From<exif::Error> for IAError {
    fn from(err: exif::Error) -> IAError {
        IAError::Exif(err)
    }
}
