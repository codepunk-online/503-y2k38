use proptastic::{for_all, integers};
use y2k38::integers::{load, save};

const YEAR_2100: i64 = 4_102_444_800;

/// The test most of us write. It passes, bug
/// and all.
#[test]
fn today_survives() {
    let today = 1_798_675_200;
    assert_eq!(load(save(today)), today);
}

/// The rule: what you save is what you load.
#[proptastic::property]
#[test]
fn time_survives_saving() {
    let moments = integers()
        .at_least(0)
        .at_most(YEAR_2100);
    for_all(moments).check(|moment| {
        let loaded = load(save(moment));
        assert_eq!(loaded, moment);
    });
}
