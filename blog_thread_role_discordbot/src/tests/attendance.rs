use super::*;
use serenity::model::{Timestamp, id::UserId};

#[test]
fn attendance_preserves_deadline_boundaries_and_missing_messages() {
    let midnight = utc("2026-12-07T00:00:00+09:00");
    let nine = utc("2026-12-07T09:00:00+09:00");
    for (first, expected) in [
        (Some("2026-11-30T09:00:00+09:00"), Attendance::Present),
        (
            Some("2026-12-06T23:59:59.999999999+09:00"),
            Attendance::Present,
        ),
        (Some("2026-12-07T00:00:00+09:00"), Attendance::Late),
        (Some("2026-12-07T04:30:00+09:00"), Attendance::Late),
        (Some("2026-12-07T09:00:00+09:00"), Attendance::Late),
        (
            Some("2026-12-07T09:00:00.000000001+09:00"),
            Attendance::Absent,
        ),
        (None, Attendance::Absent),
    ] {
        assert_eq!(
            attendance(first.map(utc), midnight, nine),
            expected,
            "{first:?}"
        );
    }
}

fn message(user: u64, time: &str, bot: bool) -> Message {
    let mut message = Message::default();
    message.author.id = UserId::new(user);
    message.author.bot = bot;
    message.timestamp = Timestamp::from(utc(time));
    message
}

#[test]
fn first_message_is_earliest_per_user_regardless_of_fetch_order() {
    let mut times = HashMap::new();
    for message in [
        message(1, "2026-12-07T08:00:00+09:00", false),
        message(2, "2026-12-07T01:00:00+09:00", false),
        message(1, "2026-12-06T23:00:00+09:00", false),
        message(1, "2026-12-07T02:00:00+09:00", false),
    ] {
        record_first_message(&mut times, &message);
    }
    assert_eq!(times.len(), 2);
    assert_eq!(times[&UserId::new(1)], utc("2026-12-06T23:00:00+09:00"));
    assert_eq!(times[&UserId::new(2)], utc("2026-12-07T01:00:00+09:00"));
    assert_eq!(
        attendance(
            times.get(&UserId::new(1)).copied(),
            utc("2026-12-07T00:00:00+09:00"),
            utc("2026-12-07T09:00:00+09:00"),
        ),
        Attendance::Present
    );
}

#[test]
fn bot_messages_do_not_count_as_participation() {
    let mut times = HashMap::new();
    record_first_message(&mut times, &message(1, "2026-12-06T12:00:00+09:00", true));
    assert!(times.is_empty());
}
