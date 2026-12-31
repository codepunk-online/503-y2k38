use jiff::Timestamp;

/// Save a moment as seconds since 1970, the way old 32-bit systems do.
pub fn save(moment: Timestamp) -> i32 {
    moment.as_second() as i32
}

/// Read a saved moment back.
pub fn load(saved: i32) -> Timestamp {
    Timestamp::from_second(saved.into())
        .expect("jiff holds it")
}
