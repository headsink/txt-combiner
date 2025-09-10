use clap::Parser;
use std::process;
use txt_combiner::{cli::Args, run};

fn main() {
    let args = Args::parse();
    if let Err(e) = run(args) {
        eprintln!("Application error: {}", e);
        process::exit(1);
    }
}
