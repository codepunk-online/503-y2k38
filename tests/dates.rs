use jiff::civil::{Date, date};
use proptastic::{dates, for_all};
use y2k38::dates::{load, save};

/// The test most of us write. It passes, bug
/// and all.
#[test]
fn today_survives() {
    let today = date(2026, 12, 31);
    assert_eq!(load(save(today)), today);
}

/// The rule: what you save is what you load.
#[proptastic::property]
#[test]
fn dates_survive_saving() {
    for_all(dates::<Date>()).check(|day| {
        assert_eq!(load(save(day)), day);
    });
}
