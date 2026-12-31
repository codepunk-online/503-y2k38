use jiff::civil::Date;
use jiff::{Timestamp, tz::TimeZone};

/// Save a date as seconds since 1970, the way old 32-bit systems do.
pub fn save(day: Date) -> i32 {
    seconds_since_1970(day) as i32
}

/// Read a saved date back.
pub fn load(saved: i32) -> Date {
    date_at(saved.into())
}

fn seconds_since_1970(day: Date) -> i64 {
    let midnight = day
        .in_tz("UTC")
        .expect("midnight exists in UTC");
    midnight.timestamp().as_second()
}

fn date_at(seconds: i64) -> Date {
    let moment =
        Timestamp::from_second(seconds)
            .expect("jiff holds it");
    moment
        .to_zoned_datetime(TimeZone::UTC)
        .date()
}
