use std::collections::BTreeSet;

use crate::assets::Sizes;

#[derive(Debug, PartialEq)]
pub enum Change {
    Added { size: u64 },
    Removed { size: u64 },
    Resized { before: u64, after: u64 },
}

/// Lists the files that differ between two builds, sorted by name.
pub fn compare(old: &Sizes, new: &Sizes) -> Vec<(String, Change)> {
    let names: BTreeSet<_> = old.keys().chain(new.keys()).collect();
    let mut changes = Vec::new();

    for name in names {
        let change = match (old.get(name), new.get(name)) {
            (None, Some(&size)) => Change::Added { size },
            (Some(&size), None) => Change::Removed { size },
            (Some(&before), Some(&after)) if before != after => Change::Resized { before, after },
            _ => continue,
        };

        changes.push((name.clone(), change));
    }

    changes
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build(name: &str, size: u64) -> Sizes {
        Sizes::from([(name.to_string(), size)])
    }

    #[test]
    fn finds_an_added_file() {
        let changes = compare(&Sizes::new(), &build("index.js", 10));

        assert_eq!(
            changes,
            [("index.js".to_string(), Change::Added { size: 10 })]
        );
    }

    #[test]
    fn finds_a_removed_file() {
        let changes = compare(&build("index.js", 10), &Sizes::new());

        assert_eq!(
            changes,
            [("index.js".to_string(), Change::Removed { size: 10 })]
        );
    }

    #[test]
    fn finds_a_resized_file() {
        let changes = compare(&build("index.js", 10), &build("index.js", 15));

        assert_eq!(
            changes,
            [(
                "index.js".to_string(),
                Change::Resized {
                    before: 10,
                    after: 15
                }
            )]
        );
    }

    #[test]
    fn skips_a_file_with_the_same_size() {
        let changes = compare(&build("index.js", 10), &build("index.js", 10));

        assert_eq!(changes, []);
    }
}
