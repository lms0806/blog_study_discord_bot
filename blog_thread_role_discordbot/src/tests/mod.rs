use super::*;

mod attendance;
mod schedule;

fn kst(value: &str) -> DateTime<FixedOffset> {
    DateTime::parse_from_rfc3339(value).unwrap()
}

fn utc(value: &str) -> DateTime<Utc> {
    kst(value).with_timezone(&Utc)
}
