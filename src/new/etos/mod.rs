//! etos, via mlibc.
//!
//! Most bindings still live in `crate::unix::etos` (generated from mlibc's
//! headers); this only re-exports the shared POSIX pieces that `crate::new`
//! expects every unix target to provide.

pub(crate) mod unistd;
