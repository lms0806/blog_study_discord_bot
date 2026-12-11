use super::*;

#[test]
fn next_run_respects_monday_nine_boundary() {
    for (now, expected) in [
        ("2026-12-07T08:59:59+09:00", "2026-12-07T09:00:00+09:00"),
        ("2026-12-07T09:00:00+09:00", "2026-12-14T09:00:00+09:00"),
        ("2026-12-07T09:00:01+09:00", "2026-12-14T09:00:00+09:00"),
    ] {
        assert_eq!(next_monday_9_kst_as_utc(utc(now)), utc(expected), "{now}");
    }
}

#[test]
fn next_run_uses_kst_for_every_other_weekday() {
    for day in 8..=13 {
        let now = utc(&format!("2026-12-{day:02}T00:00:00+09:00"));
        assert_eq!(
            next_monday_9_kst_as_utc(now),
            utc("2026-12-14T09:00:00+09:00")
        );
    }
}

#[test]
fn schedule_crosses_year_boundary() {
    assert_eq!(
        next_monday_9_kst_as_utc(utc("2026-12-31T23:59:59+09:00")),
        utc("2027-01-04T09:00:00+09:00")
    );
}

#[test]
fn week_start_is_monday_midnight_including_across_years() {
    for (now, expected) in [
        ("2026-12-07T00:00:00+09:00", "2026-12-07T00:00:00+09:00"),
        ("2026-12-13T23:59:59+09:00", "2026-12-07T00:00:00+09:00"),
        ("2027-01-01T09:00:00+09:00", "2026-12-28T00:00:00+09:00"),
    ] {
        assert_eq!(this_week_monday_midnight_kst(kst(now)), kst(expected));
    }
}
