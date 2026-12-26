use std::fmt;

/// A number of bytes that prints as `512 B` or `1.50 kB`.
pub struct Size(pub u64);

impl fmt::Display for Size {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.0 < 1000 {
            write!(f, "{} B", self.0)
        } else {
            write!(f, "{:.2} kB", self.0 as f64 / 1000.0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prints_small_sizes_in_bytes() {
        assert_eq!(Size(999).to_string(), "999 B");
    }

    #[test]
    fn prints_large_sizes_in_kilobytes() {
        assert_eq!(Size(1500).to_string(), "1.50 kB");
    }
}
