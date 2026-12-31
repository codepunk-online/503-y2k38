//! The Year 2038 bug, three ways. Each module saves time as a 32-bit count of seconds since 1970,
//! the way old systems do, so its property test fails. The bug is there on purpose.

pub mod dates;
pub mod integers;
pub mod moments;
