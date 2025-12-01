Automatically separate images by who took each photo.

Me and friends commonly add many vacation photos into an online shared
album. It is easy to download all the photos into an album, but I
would like to preserve authorship (who shot each photo?). This
metadata is not always packaged with the photo (like with Google
Photos). It is possible to manually select photos for each person and
download them separately, but this is tedious.

One proxy for photo shooter is the camera model in the EXIF metadata,
since (usually) not everyone has the same model.

This tool:

- Goes through all the images in a directory, finding their camera models.

- Asks the user to assign a name to each model.

- Creates soft links in a directory named for each shooter.

# TODO

- Consider using the `thiserror` or `anyhow` crates for error handling.
