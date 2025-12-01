use clap::Parser;
use std::io;
use std::path::PathBuf;
use stderrlog;

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    /// Path to the image directory.
    path: PathBuf,
    /// Use absolute paths for the generated symlinks.
    #[arg(short, long, action, long_help)]
    absolute_paths: bool,
    /// Use relative paths for the generated symlinks.
    #[arg(short, long, action, long_help)]
    relative_paths: bool,
    /// Increase logging.
    #[arg(short, action = clap::ArgAction::Count)]
    verbosity: u8,
}

use img_attributer::attribute_images;
mod path_type;

fn main() -> Result<(), std::io::Error> {
    // Parse args.
    let args = Cli::parse();

    // Initialize logging.
    stderrlog::new()
        .module(module_path!())
        .verbosity((args.verbosity + 1) as usize)
        .init()
        .unwrap();

    // Check the arguments.
    let absolute_paths =
        path_type::symlink_absolute_check(args.absolute_paths, args.relative_paths, &args.path);

    let stdin = io::stdin().lock();
    let stdout = io::stdout();
    attribute_images(stdin, stdout, &args.path, absolute_paths)?;
    Ok(())
}
