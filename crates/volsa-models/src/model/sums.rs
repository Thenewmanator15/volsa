//! The check of a network file against its entry in the list: there, of the size given, and
//! with the SHA-256 given, summed a block at a time.

use std::fmt::Write as _;
use std::fs::File;
use std::io::{self, ErrorKind, Read};
use std::path::Path;

use sha2::{Digest, Sha256};

use super::{Entry, ModelError, Role};

/// How many bytes of a file are read at once when its sum is worked out.
const BLOCK: usize = 1 << 20;

/// Checks one network file against its entry: it is there, it is no larger than `limit`, it
/// has the size and the sum the list gives. A file that cannot be read to its end counts as
/// not matching.
pub(super) fn check_file(
    path: &Path,
    entry: &Entry,
    limit: u64,
    role: Role,
) -> Result<(), ModelError> {
    let file = File::open(path).map_err(|_| ModelError::Missing(role))?;
    let metadata = file.metadata().map_err(|_| ModelError::Missing(role))?;
    if !metadata.is_file() {
        return Err(ModelError::Missing(role));
    }
    if metadata.len() != entry.bytes || entry.bytes > limit {
        return Err(ModelError::WrongSize(role));
    }
    let sum = sum_of(file.take(limit)).map_err(|_| ModelError::WrongSum(role))?;
    if sum.eq_ignore_ascii_case(&entry.sha256) {
        Ok(())
    } else {
        Err(ModelError::WrongSum(role))
    }
}

/// The SHA-256 of the first `limit` bytes of a file, in lower-case hex: of the whole file when
/// it is no longer. It reads a block at a time, so a file of any size is summed in the same
/// small amount of memory.
///
/// # Errors
///
/// When the file cannot be opened or read to its end.
pub fn file_sum(path: &Path, limit: u64) -> io::Result<String> {
    sum_of(File::open(path)?.take(limit))
}

/// The SHA-256 of everything `source` gives, in lower-case hex. It reads a block at a time,
/// so a file of any size is summed in the same small amount of memory.
pub(super) fn sum_of(mut source: impl Read) -> io::Result<String> {
    let mut hasher = Sha256::new();
    let mut block = vec![0_u8; BLOCK];
    loop {
        match source.read(&mut block) {
            Ok(0) => break,
            Ok(count) => hasher.update(block.get(..count).unwrap_or_default()),
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
    Ok(hex(&hasher.finalize()))
}

/// Bytes as lower-case hex digits.
pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut text, byte| {
        // Writing to a string cannot fail.
        let _ = write!(text, "{byte:02x}");
        text
    })
}
