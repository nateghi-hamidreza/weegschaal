const HASH_LENGTH: usize = 8;

/// Removes build hashes, so `index-B4x9Kq2a.js` becomes `index.js`.
pub fn strip_hash(path: &str) -> String {
    path.split('.')
        .map(strip_hash_suffix)
        .collect::<Vec<_>>()
        .join(".")
}

fn strip_hash_suffix(part: &str) -> &str {
    let hash_start = part.len().saturating_sub(HASH_LENGTH);
    let Some((name, suffix)) = part.split_at_checked(hash_start) else {
        return part;
    };

    match name.strip_suffix('-') {
        Some(name) if is_hash(suffix) => name,
        _ => part,
    }
}

fn is_hash(text: &str) -> bool {
    let has_valid_characters = text
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    let has_digit_or_uppercase = text
        .chars()
        .any(|c| c.is_ascii_digit() || c.is_ascii_uppercase());

    has_valid_characters && has_digit_or_uppercase
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_the_hash() {
        assert_eq!(strip_hash("index-B4x9Kq2a.js"), "index.js");
    }

    #[test]
    fn removes_a_hash_that_contains_a_dash() {
        assert_eq!(strip_hash("index-B4x-Kq2a.js"), "index.js");
    }

    #[test]
    fn keeps_the_folder_and_every_extension() {
        assert_eq!(
            strip_hash("dist/assets/index-B4x9Kq2a.js.map"),
            "dist/assets/index.js.map"
        );
    }

    #[test]
    fn keeps_names_without_a_hash() {
        assert_eq!(strip_hash("favicon.ico"), "favicon.ico");
        assert_eq!(strip_hash("date-calendar.js"), "date-calendar.js");
    }

    #[test]
    fn keeps_names_with_accents() {
        assert_eq!(strip_hash("café1234567.js"), "café1234567.js");
    }
}
