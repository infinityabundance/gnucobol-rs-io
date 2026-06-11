#![forbid(unsafe_code)]
//! # gnucobol-rs-io
//!
//! Real OS file I/O for fixed-record COBOL files, layered over the **oracle-proven** [`gnucobol-rs`]
//! sequential record + FILE STATUS primitives. The core proves the *byte semantics* of record framing and
//! status codes in memory (the `GNURUST.FILE.SEQUENTIAL.1` and `GNURUST.FILE.STATUS.1` courts); this crate
//! adds the OS layer the core deliberately omits — opening, reading, and writing actual files — while
//! reusing the proven framing/status logic unchanged.
//!
//! ```no_run
//! use gnucobol_rs_io::{read_file, write_file, FileOrg};
//! write_file("custs.dat", &[b"AAAA", b"BBBB"], FileOrg::RecordSequential, 4).unwrap();
//! for r in read_file("custs.dat", FileOrg::RecordSequential, 4).unwrap() {
//!     println!("{:?} status={}", r.record, r.status);
//! }
//! ```
//!
//! Faithful-port satellite of the gnucobol-rs ecosystem. LGPL-3.0-or-later (faithful derivative of
//! GnuCOBOL/libcob; FSF copyright retained). gnucobol-rs-* depend on the core; the core does not depend on them.

use std::path::Path;

pub use gnucobol_rs::file_seq::{FileOrg, SeqRead};

/// The admitted COBOL FILE STATUS codes (proven deterministic by `GNURUST.FILE.STATUS.1`).
pub mod status {
    /// successful OPEN / READ.
    pub const SUCCESS: &str = "00";
    /// end of file on READ NEXT.
    pub const EOF: &str = "10";
    /// OPEN INPUT of a non-existent file.
    pub const NOT_FOUND: &str = "35";
    /// CLOSE attempted on a file that is not open.
    pub const CLOSE_NOT_OPEN: &str = "42";
    /// READ NEXT after AT END (past EOF).
    pub const READ_PAST_EOF: &str = "46";
}

/// A file-access failure: either an admitted FILE STATUS code, or a host I/O error outside the
/// deterministic FILE STATUS subset (status-30 territory — environment-dependent, never faked into the subset).
#[derive(Debug)]
pub enum FileError {
    /// An admitted FILE STATUS code (e.g. [`status::NOT_FOUND`]).
    Status(&'static str),
    /// A host I/O error the deterministic subset does not model.
    Io(std::io::Error),
}

impl std::fmt::Display for FileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FileError::Status(s) => write!(f, "FILE STATUS {s}"),
            FileError::Io(e) => write!(f, "host I/O error (status 30 territory): {e}"),
        }
    }
}
impl std::error::Error for FileError {}

/// OPEN INPUT + read every record using the proven sequential record logic. The final element carries
/// `at_end == true` with FILE STATUS `"10"`. A missing file fails closed with FILE STATUS `"35"`.
pub fn read_file(
    path: impl AsRef<Path>,
    org: FileOrg,
    record_len: usize,
) -> Result<Vec<SeqRead>, FileError> {
    let bytes = std::fs::read(path).map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => FileError::Status(status::NOT_FOUND),
        _ => FileError::Io(e),
    })?;
    Ok(gnucobol_rs::file_seq::read_sequential(&bytes, org, record_len))
}

/// OPEN OUTPUT + write all records using the proven sequential write logic (fixed-width framing for
/// RECORD SEQUENTIAL, newline-delimited for LINE SEQUENTIAL).
pub fn write_file(
    path: impl AsRef<Path>,
    records: &[&[u8]],
    org: FileOrg,
    record_len: usize,
) -> Result<(), FileError> {
    let bytes = gnucobol_rs::file_seq::write_sequential(records, org, record_len);
    std::fs::write(path, bytes).map_err(FileError::Io)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("gnucobol_rs_io_{name}"))
    }

    #[test]
    fn record_sequential_round_trip() {
        let p = tmp("rec");
        write_file(&p, &[b"AAAA", b"BBBB", b"CC"], FileOrg::RecordSequential, 4).unwrap();
        let recs = read_file(&p, FileOrg::RecordSequential, 4).unwrap();
        // 3 data records (last padded) + a final AT END marker.
        let data: Vec<_> = recs.iter().filter(|r| !r.at_end).collect();
        assert_eq!(data.len(), 3);
        assert_eq!(data[0].record, b"AAAA");
        assert_eq!(data[2].record, b"CC  "); // fixed-width pad
        assert!(data.iter().all(|r| r.status == status::SUCCESS));
        assert!(recs.last().unwrap().at_end && recs.last().unwrap().status == status::EOF);
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn missing_file_is_status_35() {
        match read_file(tmp("does_not_exist_xyz"), FileOrg::RecordSequential, 4) {
            Err(FileError::Status(s)) => assert_eq!(s, status::NOT_FOUND),
            other => panic!("expected status 35, got {other:?}"),
        }
    }

    #[test]
    fn line_sequential_round_trip() {
        let p = tmp("lin");
        write_file(&p, &[b"AB", b"XY"], FileOrg::LineSequential, 8).unwrap();
        let recs = read_file(&p, FileOrg::LineSequential, 8).unwrap();
        let data: Vec<_> = recs.iter().filter(|r| !r.at_end).collect();
        assert_eq!(data.len(), 2);
        assert_eq!(data[0].record, b"AB      "); // padded to record_len
        let _ = std::fs::remove_file(&p);
    }
}
