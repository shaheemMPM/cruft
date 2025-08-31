use clap::Parser;
use std::path::PathBuf;

/// cruft — sweep project cruft (first target: node_modules)
#[derive(Parser, Debug)]
#[command(name = "cruft")]
#[command(
    version,
    about = "Find & remove node_modules under a path (expandable cleaner)."
)]
pub struct Cli {
    /// Path to scan (defaults to current directory)
    #[arg(value_name = "PATH", default_value = ".")]
    pub path: PathBuf,
}

impl Cli {
    pub fn parse() -> Self {
        <Cli as clap::Parser>::parse()
    }
}
