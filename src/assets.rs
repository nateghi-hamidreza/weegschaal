use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};

use crate::hash::strip_hash;

pub type Sizes = BTreeMap<String, u64>;

struct Asset {
    path: PathBuf,
    size: u64,
}

/// Adds up the file sizes in a build, grouped by name without the hash.
pub fn read_sizes(folder: &Path) -> io::Result<Sizes> {
    let mut sizes = Sizes::new();

    for asset in read_assets(folder)? {
        let path = asset.path.strip_prefix(folder).unwrap_or(&asset.path);
        let name = strip_hash(&path.display().to_string());

        *sizes.entry(name).or_default() += asset.size;
    }

    Ok(sizes)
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
