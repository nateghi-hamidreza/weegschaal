use std::{
    env, fs, io,
    path::{Path, PathBuf},
    process,
};

struct Asset {
    path: PathBuf,
    size: u64,
}

fn main() {
    let Some(folder) = env::args().nth(1) else {
        eprintln!("Usage: weegschaal <folder>");
        process::exit(1);
    };

    let assets = match read_assets(Path::new(&folder)) {
        Ok(assets) => assets,
        Err(error) => {
            eprintln!("Cannot read {folder}: {error}");
            process::exit(1);
        }
    };

    for asset in assets {
        println!("{} {} bytes", asset.path.display(), asset.size);
    }
}

fn read_assets(folder: &Path) -> io::Result<Vec<Asset>> {
    let mut assets = Vec::new();

    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let metadata = entry.metadata()?;

        if metadata.is_dir() {
            assets.extend(read_assets(&entry.path())?);
        } else if metadata.is_file() {
            assets.push(Asset {
                path: entry.path(),
                size: metadata.len(),
            });
        }
    }

    Ok(assets)
}
