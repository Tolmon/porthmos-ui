use std::time::Duration;

use super::*;

const fn s(seconds: u64) -> Duration {
    Duration::from_secs(seconds)
}

#[test]
fn loading_shows_nothing_at_first_then_a_spinner_then_a_slow_note_then_gives_up() {
    assert_eq!(phase(Duration::from_millis(149)), Phase::Hidden);
    assert_eq!(phase(Duration::from_millis(150)), Phase::Spinning);
    assert_eq!(phase(Duration::from_millis(9_999)), Phase::Spinning);
    assert_eq!(phase(s(10)), Phase::Slow);
    assert_eq!(phase(s(59)), Phase::Slow);
    assert_eq!(phase(s(60)), Phase::GaveUp);
}

#[test]
fn a_fresh_failure_is_retried_after_five_seconds() {
    assert_eq!(next_retry(Duration::ZERO), Some(s(5)));
}

#[test]
fn the_retry_countdown_runs_down_inside_each_five_second_slot() {
    assert_eq!(next_retry(s(2)), Some(s(3)));
    assert_eq!(next_retry(s(5)), Some(s(5)));
    assert_eq!(next_retry(Duration::from_millis(9_500)), Some(Duration::from_millis(500)));
}

#[test]
fn the_last_automatic_retry_is_at_one_minute_and_none_follows() {
    assert_eq!(next_retry(s(55)), Some(s(5)));
    assert_eq!(next_retry(s(59)), Some(s(1)));
    assert_eq!(next_retry(s(60)), None);
    assert_eq!(next_retry(s(600)), None);
}

#[test]
fn twelve_automatic_attempts_fit_in_the_cap() {
    let (mut at, mut attempts) = (Duration::ZERO, 0);
    while let Some(wait) = next_retry(at) {
        at += wait;
        attempts += 1;
    }
    assert_eq!((attempts, at), (12, s(60)));
}
