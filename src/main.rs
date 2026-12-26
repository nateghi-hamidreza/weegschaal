use std::{env, process};

fn main() {
    let Some(folder) = env::args().nth(1) else {
        eprintln!("Usage: weegschaal <folder>");
        process::exit(1);
    };

    println!("Weighing {folder}");
}
