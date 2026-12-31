/// Save a moment, in seconds since 1970, the way old 32-bit systems do.
pub fn save(moment: i64) -> i32 {
    moment as i32
}

/// Read a saved moment back.
pub fn load(saved: i32) -> i64 {
    i64::from(saved)
}
