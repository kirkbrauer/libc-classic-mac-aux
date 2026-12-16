//! Classic Mac OS (System 1 to Mac OS 9) over the clang-retro Mac SDK's C library.
//!
//! Its definitions are in `src/unix/macosclassic`, generated from or checked against the
//! headers of that library (picolibc plus the SDK's Mac layer).

pub(crate) mod unistd;
