use clap::Parser;
use file_combiner::{run, cli::Args};
use std::process;

fn main() {
    let args = Args::parse();
    if let Err(e) = run(args) {
        eprintln!("Application error: {}", e);
        process::exit(1);
    }
}
