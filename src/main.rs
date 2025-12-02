use clap::Parser;
use std::io;
use std::path::PathBuf;
use stderrlog;

mod path_type;

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    /// Path to the image directory.
    path: PathBuf,
    /// Which style of symlink should be created.
    #[arg(value_enum, short, long, long_help, default_value_t = path_type::PathOptions::Default)]
    symlink_style: path_type::PathOptions,
    /// Increase logging.
    #[arg(short, action = clap::ArgAction::Count)]
    verbosity: u8,
}

use img_attributer::attribute_images;
use img_attributer::error::IAError;

fn main() -> Result<(), IAError> {
    // Parse args.
    let args = Cli::parse();

    // Initialize logging.
    stderrlog::new()
        .module(module_path!())
        .verbosity(args.verbosity.saturating_add(1) as usize)
        .init()
        .expect("Logging failed to initialize.");

    // Check the arguments.
    let absolute_paths = path_type::symlink_absolute_check(&args.symlink_style, &args.path);

    let stdin = io::stdin().lock();
    let stdout = io::stdout();
    attribute_images(stdin, stdout, &args.path, absolute_paths)?;
    Ok(())
}
