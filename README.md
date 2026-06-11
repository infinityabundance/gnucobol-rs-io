# gnucobol-rs-io

gnucobol-rs file subsystems: COBOL file primitives (OPEN/READ/WRITE/START/REWRITE/DELETE) + indexed/relative/ISAM drivers over OS storage.

A faithful-port satellite of the **gnucobol-rs** ecosystem -- an oracle-first Rust compatibility court for
GnuCOBOL 3.2 (byte-exact vs the real cobc/libcob, fail-closed, receipt-backed). This crate ports: file I/O + indexed/relative organizations (libcob/fileio.c).

## Profile
Intended: **std (file/OS); safe wrappers**.

## Ecosystem
- gnucobol-rs (core) = oracle-proven data-division primitives (PIC, layout, COMP-3, MOVE, VALUE, arithmetic).
- gnucobol-rs-exec / -io / -intrinsics / -link / -tui = the modular runtime satellites (this is one).
- gnucobol-rs-* MAY depend on the gnucobol-rs core; the core MUST NOT depend on a satellite.
- kobold-* (Apache-2.0, separate repos) = the forensic-intelligence layer ABOVE the ecosystem.

## License
**LGPL-3.0-or-later** (faithful derivative of GnuCOBOL/libcob; FSF copyright retained). See COPYING.LESSER + COPYING.

## Status
Scaffold only -- repo initialized, no implementation yet. Implementation follows the split/planning pass.
