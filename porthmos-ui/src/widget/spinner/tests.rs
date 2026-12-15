use std::f32::consts::TAU;
use std::time::Duration;

use super::{PERIOD, angle};

#[test]
fn the_ring_starts_at_zero_and_comes_back_after_one_period() {
    assert_eq!(angle(Duration::ZERO), 0.0);
    assert_eq!(angle(PERIOD), 0.0);
    assert_eq!(angle(PERIOD * 7), 0.0);
}

#[test]
fn half_a_period_is_half_a_turn() {
    assert!((angle(PERIOD / 2) - TAU / 2.0).abs() < 1e-4);
}
