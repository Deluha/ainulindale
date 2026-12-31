//! Turns songs into land and sound.
//!
//! The same song must give the same bytes on every device. `no_std` helps to keep
//! that promise: without the standard library there is no clock, no randomness and
//! none of the device's own maths functions. All maths beyond `+ - * /` comes from
//! the `libm` package.

#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod answer;
pub mod choir;
pub mod conductor;
pub mod globe;
pub mod harshness;
pub mod land;
pub mod moments;
pub mod performance;
mod room;
pub mod song;
pub mod sound;
pub mod theme;
pub mod vector;
pub mod vibration;

/// Written into every song. 0 means "before the first release": such songs may
/// give a different land in a later build.
pub const ENGINE_VERSION: u32 = 0;
