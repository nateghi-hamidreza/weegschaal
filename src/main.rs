mod assets;
mod compare;
mod gzip;
mod hash;
mod size;
mod table;

use std::{
    path::{Path, PathBuf},
    process,
};

use clap::Parser;

use assets::{Sizes, read_sizes};
use compare::compare;
use size::Size;

#[derive(Parser)]
#[command(version, about)]
struct Args {
    /// Folder with the old build
    old: PathBuf,

    /// Folder with the new build
    new: PathBuf,

    /// Largest gzip size allowed for the new build, in kB
    #[arg(long, value_name = "KB")]
    budget: Option<u32>,
}

fn main() {
    let args = Args::parse();
    let old = read_or_exit(&args.old);
    let new = read_or_exit(&args.new);

    let changes = compare(&old, &new);

    if changes.is_empty() {
        println!("No size changes.");
    } else {
        println!("{}", table::render(&changes));
    }

    if let Some(budget) = args.budget {
        check_budget(&new, budget);
    }
}

fn read_or_exit(folder: &Path) -> Sizes {
    read_sizes(folder).unwrap_or_else(|error| {
        eprintln!("Cannot read {}: {error}", folder.display());
        process::exit(1);
    })
}

fn check_budget(sizes: &Sizes, budget: u32) {
    let total = Size(sizes.values().sum());
    let limit = Size(u64::from(budget) * 1000);

    if total.0 > limit.0 {
        eprintln!("Over budget: the build is {total}, the limit is {limit}.");
        process::exit(1);
    }

    println!("Within budget: the build is {total}, the limit is {limit}.");
}
