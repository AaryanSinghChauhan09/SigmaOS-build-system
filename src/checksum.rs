use crate::error::BuildError;
use sha2::{Digest, Sha256};
use std::io::{BufRead, BufReader};
use std::path::Path;

/// Compute SHA-256 of a file by streaming; return lowercase hex string.
pub fn sha256_file(path: &Path) -> Result<String, BuildError> {
    let file = std::fs::File::open(path)?;
    let mut reader = BufReader::new(file);
    let mut hasher = Sha256::new();
    loop {
        let buf = reader.fill_buf()?;
        if buf.is_empty() {
            break;
        }
        hasher.update(buf);
        let len = buf.len();
        reader.consume(len);
    }
    Ok(hex::encode(hasher.finalize()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn sha256_known_content() {
        let tmp = tempfile_path();
        {
            let mut f = std::fs::File::create(&tmp).unwrap();
            f.write_all(b"hello world").unwrap();
        }
        let digest = sha256_file(&tmp).unwrap();
        assert_eq!(digest.len(), 64);
        assert!(digest.chars().all(|c| c.is_ascii_hexdigit()));
        let _ = std::fs::remove_file(&tmp);
    }

    #[test]
    fn sha256_deterministic() {
        let tmp = tempfile_path();
        {
            let mut f = std::fs::File::create(&tmp).unwrap();
            std::io::Write::write_all(&mut f, b"deterministic test data").unwrap();
        }
        let d1 = sha256_file(&tmp).unwrap();
        let d2 = sha256_file(&tmp).unwrap();
        assert_eq!(d1, d2);
        let _ = std::fs::remove_file(&tmp);
    }

    fn tempfile_path() -> std::path::PathBuf {
        std::env::temp_dir().join(format!("checksum-test-{}", std::process::id()))
    }
}
