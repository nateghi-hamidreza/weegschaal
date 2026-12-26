mod assets;
mod compare;
mod hash;

use std::{env, path::Path, process};

use assets::{Sizes, read_sizes};
use compare::{Change, compare};

fn main() {
    let mut args = env::args().skip(1);
    let (Some(old), Some(new)) = (args.next(), args.next()) else {
        eprintln!("Usage: weegschaal <old-folder> <new-folder>");
        process::exit(1);
    };

    let changes = compare(&read_or_exit(&old), &read_or_exit(&new));

    for (name, change) in changes {
        match change {
            Change::Added { size } => println!("added {name}: {size} bytes"),
            Change::Removed { size } => println!("removed {name}: {size} bytes"),
            Change::Resized { before, after } => {
                println!("resized {name}: {before} -> {after} bytes");
            }
        }
    }
}

fn read_or_exit(folder: &str) -> Sizes {
    read_sizes(Path::new(folder)).unwrap_or_else(|error| {
        eprintln!("Cannot read {folder}: {error}");
        process::exit(1);
    })
}
