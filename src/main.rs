mod assets;
mod compare;
mod gzip;
mod hash;
mod size;
mod table;

use std::{env, path::Path, process};

use assets::{Sizes, read_sizes};
use compare::compare;

fn main() {
    let mut args = env::args().skip(1);
    let (Some(old), Some(new)) = (args.next(), args.next()) else {
        eprintln!("Usage: weegschaal <old-folder> <new-folder>");
        process::exit(1);
    };

    let changes = compare(&read_or_exit(&old), &read_or_exit(&new));

    if changes.is_empty() {
        println!("No size changes.");
    } else {
        println!("{}", table::render(&changes));
    }
}

fn read_or_exit(folder: &str) -> Sizes {
    read_sizes(Path::new(folder)).unwrap_or_else(|error| {
        eprintln!("Cannot read {folder}: {error}");
        process::exit(1);
    })
}
