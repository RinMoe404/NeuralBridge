use std::fs::File;
use std::io::Read;
use std::path::Path;

use sha2::{Digest, Sha256};

use crate::error::{NbError, Result};

/// Lowercase hexadecimal SHA-256 of a file, streamed in chunks.
pub fn sha256_file(path: &Path) -> Result<String> {
    let metadata =
        std::fs::metadata(path).map_err(|e| NbError::io(format!("stat {}", path.display()), e))?;
    if !metadata.is_file() {
        return Err(NbError::new(
            crate::error::codes::IO_FAILURE,
            format!("not a regular file: {}", path.display()),
        ));
    }

    let mut file =
        File::open(path).map_err(|e| NbError::io(format!("open {}", path.display()), e))?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 1024 * 1024];
    loop {
        let read = file
            .read(&mut buffer)
            .map_err(|e| NbError::io(format!("read {}", path.display()), e))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hex::encode(hasher.finalize()))
}

pub fn sha256_bytes(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

pub fn is_sha256(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Verify a file against an expected digest. The comparison is constant-time
/// enough for integrity checks and accepts uppercase input.
pub fn verify_sha256(path: &Path, expected: &str) -> Result<bool> {
    if !is_sha256(expected) {
        return Err(NbError::new(
            crate::error::codes::RESOURCE_HASH_MISSING,
            format!("invalid expected SHA-256 digest: {expected}"),
        ));
    }
    let actual = sha256_file(path)?;
    Ok(actual.eq_ignore_ascii_case(expected.trim()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digest_of_known_text() {
        assert_eq!(
            sha256_bytes(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn digest_validation() {
        assert!(is_sha256(&"a".repeat(64)));
        assert!(!is_sha256("abc"));
    }
}
