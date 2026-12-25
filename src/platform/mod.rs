//! Everything that differs between Windows and other systems.
//! Windows is the real target. The other version exists so that the app can be
//! developed and tested on Linux.

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use self::windows::*;

#[cfg(not(windows))]
mod other;
#[cfg(not(windows))]
pub use self::other::*;
