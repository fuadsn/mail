use chrono::TimeZone;
use flectar_mail_core::caldav::rrule::expand;

const DAY: i64 = 86_400_000;
const HOUR: i64 = 3_600_000;

#[test]
fn yearly_nth_weekday_in_one_month() {
    let utc = |year, month, day| {
        chrono::Utc
            .with_ymd_and_hms(year, month, day, 0, 0, 0)
            .unwrap()
            .timestamp_millis()
    };
    let start = utc(2026, 3, 15);
    let actual = expand(
        "FREQ=YEARLY;BYMONTH=3;BYDAY=3SU;INTERVAL=2;COUNT=2",
        start,
        DAY,
        true,
        None,
        utc(2028, 1, 1),
        utc(2029, 1, 1),
    )
    .unwrap();
    assert_eq!(
        actual.iter().map(|occ| occ.start).collect::<Vec<_>>(),
        [utc(2028, 3, 19)]
    );
    let later = expand(
        "FREQ=YEARLY;BYMONTH=3;BYDAY=3SU;INTERVAL=2;COUNT=2",
        start,
        DAY,
        true,
        None,
        utc(2030, 1, 1),
        utc(2031, 1, 1),
    )
    .unwrap();
    assert!(later.is_empty());
    let last = expand(
        "FREQ=YEARLY;BYMONTH=3;BYDAY=-1SU",
        utc(2026, 3, 29),
        DAY,
        true,
        None,
        utc(2027, 1, 1),
        utc(2028, 1, 1),
    )
    .unwrap();
    assert_eq!(
        last.iter().map(|occ| occ.start).collect::<Vec<_>>(),
        [utc(2027, 3, 28)]
    );
}

#[test]
fn unsupported_yearly_month_shapes_fall_back() {
    let start = chrono::Utc
        .with_ymd_and_hms(2026, 3, 15, 9, 0, 0)
        .unwrap()
        .timestamp_millis();
    for rule in [
        "FREQ=YEARLY;BYMONTH=3,4;BYDAY=3SU",
        "FREQ=YEARLY;BYMONTH=13;BYDAY=3SU",
        "FREQ=YEARLY;BYMONTH=3;BYMONTH=4;BYDAY=3SU",
        "FREQ=YEARLY;BYMONTH=3;BYDAY=SU",
        "FREQ=YEARLY;BYMONTH=3;BYDAY=6SU",
        "FREQ=YEARLY;BYMONTH=3;BYDAY=3SU,4SU",
        "FREQ=YEARLY;BYMONTH=3;BYDAY=3SU;BYSETPOS=1",
        "FREQ=MONTHLY;BYMONTH=3;BYDAY=3SU",
    ] {
        assert!(
            expand(rule, start, HOUR, false, None, start, start + 365 * DAY).is_none(),
            "{rule}"
        );
    }
}
