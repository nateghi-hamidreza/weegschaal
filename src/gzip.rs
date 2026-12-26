use std::io::{self, Read};

use flate2::{Compression, read::GzEncoder};

/// Counts the bytes that are left after compressing the content.
pub fn gzip_size(content: impl Read) -> io::Result<u64> {
    let mut compressed = GzEncoder::new(content, Compression::default());

    io::copy(&mut compressed, &mut io::sink())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shrinks_repeated_text() {
        let text = "weegschaal ".repeat(100);

        let size = gzip_size(text.as_bytes()).unwrap();

        assert!(size < 100, "expected less than 100 bytes, got {size}");
    }
}
