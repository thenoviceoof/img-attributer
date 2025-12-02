Automatically separate images by who took each photo.

# Motivation

My friends and I commonly add many vacation photos into an online
shared album, like Google Photos. It is easy to download all the
photos into an album, but I would like to preserve authorship (who
shot each photo?). However, this is not packaged into the photos
themselves. The album tracks the contributor/owner of each photo, so
it is possible to manually select photos and download each person's
photos separately, but this is tedious.

One proxy for photo shooter is the camera model in the EXIF metadata,
since (usually) not everyone has the same model of camera and/or
phone. Your mileage likely varies immensely on this point.

This tool:

- Goes through all the images in a directory, finding their camera models.
- Asks the user to assign a name to each model.
- Creates soft links in a directory named for each shooter.

# Why soft links?

The idea is to have one central repository of photos, with different
views of that central repository broken out. For example, what if you
want to curate two separate photosets from the same pool of trip
photos? Copying is one option, but this takes space, unless your
fs/backups do de-duplication. Softlinks allow multiple views of the
same photo pool, without storage/compute overhead.

# TODO

- Consider using the `thiserror` or `anyhow` crates for error handling.
- Currently the softlink generation only works on Unix.
