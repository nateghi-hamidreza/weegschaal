use std::{env, fs, io, process};

struct Asset {
    name: String,
    size: u64,
}

fn main() {
    let Some(folder) = env::args().nth(1) else {
        eprintln!("Usage: weegschaal <folder>");
        process::exit(1);
    };

    let assets = match read_assets(&folder) {
        Ok(assets) => assets,
        Err(error) => {
            eprintln!("Cannot read {folder}: {error}");
            process::exit(1);
        }
    };

    for asset in assets {
        println!("{} {} bytes", asset.name, asset.size);
    }
}

fn read_assets(folder: &str) -> io::Result<Vec<Asset>> {
    let mut assets = Vec::new();

    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let metadata = entry.metadata()?;

        if metadata.is_file() {
            assets.push(Asset {
                name: entry.file_name().display().to_string(),
                size: metadata.len(),
            });
        }
    }

    Ok(assets)
}
