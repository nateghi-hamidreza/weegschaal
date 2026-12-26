use std::{env, fs, io, process};

fn main() {
    let Some(folder) = env::args().nth(1) else {
        eprintln!("Usage: weegschaal <folder>");
        process::exit(1);
    };

    if let Err(error) = print_files(&folder) {
        eprintln!("Cannot read {folder}: {error}");
        process::exit(1);
    }
}

fn print_files(folder: &str) -> io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let entry = entry?;

        if entry.file_type()?.is_file() {
            println!("{}", entry.file_name().display());
        }
    }

    Ok(())
}
