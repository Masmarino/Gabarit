use std::time::Duration;

use super::*;

#[test]
fn springs_settle_without_drifting() {
    for config in [SPRING, BOUNCY, SNAPPY] {
        let (duration, easing) = spring_curve(config);
        assert!(duration > Duration::from_millis(100) && duration < Duration::from_millis(1500));
        assert_eq!(easing(0.), 0.);
        assert_eq!(easing(1.), 1.);
    }
}

#[test]
fn the_bouncy_spring_overshoots_and_the_snappy_one_does_not() {
    let peak = |config| {
        let (_, easing) = spring_curve(config);
        (0..=100)
            .map(|i| easing(i as f32 / 100.))
            .fold(0f32, f32::max)
    };
    assert!(peak(BOUNCY) > 1.02);
    assert!(peak(SNAPPY) <= 1.001);
}

#[test]
fn less_motion_is_a_short_fade() {
    let animations = GMotion::rise(12.)
        .delay(Duration::from_millis(40))
        .animations(true, false);
    assert_eq!(animations.len(), 2);
    assert_eq!(animations[1].duration, REDUCED);
}

#[test]
fn a_motion_starts_at_nothing_and_stops_once_done() {
    for (motion, leaving) in [(GMotion::present(), false), (GMotion::rise(10.), true)] {
        assert_eq!(motion.progress(Duration::ZERO, false, leaving), (0., true));
        assert_eq!(
            motion.progress(Duration::from_secs(3), false, leaving),
            (1., false)
        );
    }
    let late = GMotion::fade().delay(Duration::from_millis(80));
    assert_eq!(
        late.progress(Duration::from_millis(40), false, false),
        (0., true)
    );
}
