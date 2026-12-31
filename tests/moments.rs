use std::time::Duration;

use jiff::Timestamp;
use proptastic::{for_all, instants};
use y2k38::moments::{load, save};

const SECOND: Duration =
    Duration::from_secs(1);

/// The rule again, for a moment in time. proptastic 1.3.0 usually shrinks this to midnight on
/// 20 January, not to 03:14:08 on the 19th, the first second that breaks.
#[proptastic::property]
#[test]
fn moments_survive_saving() {
    let moments = instants::<Timestamp>()
        .every(SECOND);
    for_all(moments).check(|moment| {
        assert_eq!(
            load(save(moment)),
            moment
        );
    });
}
