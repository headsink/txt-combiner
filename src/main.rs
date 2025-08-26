use clap::Parser;
use txt_combiner::{run, cli::Args};
use std::process;

fn main() {
    let args = Args::parse();
    if let Err(e) = run(args) {
        eprintln!("Application error: {}", e);
        process::exit(1);
    }
}
