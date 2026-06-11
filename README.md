# gnucobol-rs-io

Real OS file I/O for fixed-record COBOL files, layered over the **oracle-proven**
[`gnucobol-rs`](https://github.com/infinityabundance/gnucobol-rs) sequential-record + FILE STATUS primitives.

The core proves the *byte semantics* of record framing and status codes in memory (the
`GNURUST.FILE.SEQUENTIAL.1` and `GNURUST.FILE.STATUS.1` courts). This crate adds the OS layer the core
deliberately omits — opening, reading, writing actual files — reusing the proven logic unchanged.

```rust
use gnucobol_rs_io::{read_file, write_file, FileOrg, status};

write_file("custs.dat", &[b"AAAA", b"BBBB"], FileOrg::RecordSequential, 4)?;
for r in read_file("custs.dat", FileOrg::RecordSequential, 4)? {
    if r.at_end { assert_eq!(r.status, status::EOF); }
}
# Ok::<(), gnucobol_rs_io::FileError>(())
```

- `RECORD SEQUENTIAL` (fixed binary) and `LINE SEQUENTIAL` (newline-delimited) organizations.
- FILE STATUS codes from the admitted, proven subset (`00` / `10` / `35` / `42` / `46`); host errors outside
  the deterministic subset surface as `FileError::Io`, never faked into a status code.

## Architecture
- `gnucobol-rs` — the oracle-proven semantic primitive layer.
- `gnucobol-rs-*` — faithful-port satellites; they depend on the core, not vice-versa.

## License
LGPL-3.0-or-later — a faithful derivative of GnuCOBOL/libcob (FSF copyright retained). See COPYING.LESSER (+ COPYING).
