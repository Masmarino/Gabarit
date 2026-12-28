use crate::theme::{ActiveTheme, GTheme};
use crate::tokens::{GAnimationCurve, animations};
use gpui::{Animation, App, SpringConfig};
use std::f32::consts::PI;
use std::time::Duration;

pub const QUICK: Duration = Duration::from_millis(150);

pub const NORMAL: Duration = Duration::from_millis(250);

pub const SLOW: Duration = Duration::from_millis(350);

pub const EXIT: Duration = Duration::from_millis(160);

pub const REDUCED: Duration = Duration::from_millis(120);

pub const fn spring(response: f32, damping: f32) -> SpringConfig {
    let omega = 2.0 * PI / response;
    SpringConfig::new(omega * omega, 2.0 * damping * omega, 1.0)
}

const fn spring_of(curve: GAnimationCurve) -> SpringConfig {
    match curve {
        GAnimationCurve::Spring { response, damping } => spring(response, damping),
        _ => spring(0.3, 1.0),
    }
}

pub const SPRING: SpringConfig = spring_of(animations::PANE);

pub const BOUNCY: SpringConfig = spring_of(animations::BOUNCY);

pub const SNAPPY: SpringConfig = spring(0.28, 1.0);

pub const PAGE: SpringConfig = spring_of(animations::PAGE);

pub const SHARED: SpringConfig = spring_of(animations::SHARED);

pub const GROUND: Duration = duration_of(animations::GROUND);

const fn duration_of(curve: GAnimationCurve) -> Duration {
    match curve {
        GAnimationCurve::EaseInOut { duration }
        | GAnimationCurve::EaseOut { duration }
        | GAnimationCurve::Linear { duration } => Duration::from_millis((duration * 1000.0) as u64),
        GAnimationCurve::Spring { .. } => NORMAL,
    }
}

pub fn reduced(cx: &App) -> bool {
    cx.theme().reduce_motion
}

// The app reads the system's setting; GPUI does not.
pub fn set_reduce_motion(reduce: bool, cx: &mut App) {
    if cx.theme().reduce_motion != reduce {
        cx.global_mut::<GTheme>().reduce_motion = reduce;
        cx.refresh_windows();
    }
}

pub fn ease_out(t: f32) -> f32 {
    1. - (1. - t.clamp(0., 1.)).powi(3)
}

pub fn spring_curve(config: SpringConfig) -> (Duration, impl Fn(f32) -> f32 + 'static) {
    gpui::sampled_easing(config, 0.002)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GMotion {
    pub offset: (f32, f32),
    pub duration: Duration,
    pub delay: Duration,
    pub spring: Option<SpringConfig>,
}

impl GMotion {
    pub const fn fade() -> Self {
        GMotion {
            offset: (0., 0.),
            duration: NORMAL,
            delay: Duration::ZERO,
            spring: None,
        }
    }

    pub const fn rise(dy: f32) -> Self {
        GMotion {
            offset: (0., dy),
            ..Self::fade()
        }
    }

    pub const fn slide(dx: f32, dy: f32) -> Self {
        GMotion {
            offset: (dx, dy),
            ..Self::fade()
        }
    }

    pub const fn pop() -> Self {
        GMotion {
            offset: (0., 6.),
            spring: Some(BOUNCY),
            ..Self::fade()
        }
    }

    pub const fn present() -> Self {
        GMotion {
            offset: (0., 18.),
            spring: Some(SPRING),
            ..Self::fade()
        }
    }

    pub const fn page() -> Self {
        GMotion {
            offset: (0., animations::PAGE_RISE),
            spring: Some(PAGE),
            ..Self::fade()
        }
    }

    pub const fn ground() -> Self {
        GMotion {
            duration: GROUND,
            ..Self::fade()
        }
    }

    pub const fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration;
        self
    }

    pub const fn delay(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }

    pub const fn on_spring(mut self, config: SpringConfig) -> Self {
        self.spring = Some(config);
        self
    }

    pub(super) fn progress(&self, since: Duration, reduced: bool, exit: bool) -> (f32, bool) {
        let delay = if exit { Duration::ZERO } else { self.delay };
        let motion = GMotion {
            delay: Duration::ZERO,
            ..*self
        };
        let movement = &motion.animations(reduced, exit)[0];
        let moving = since.saturating_sub(delay).as_secs_f32();
        let t = (moving / movement.duration.as_secs_f32().max(f32::EPSILON)).min(1.);
        ((movement.easing)(t), t < 1.)
    }

    pub(super) fn animations(&self, reduced: bool, exit: bool) -> Vec<Animation> {
        let mut animations = Vec::with_capacity(2);
        if !self.delay.is_zero() {
            animations.push(Animation::new(self.delay));
        }
        let movement = if reduced {
            Animation::new(REDUCED).with_easing(gpui::ease_in_out)
        } else if exit {
            Animation::new(EXIT.min(self.duration)).with_easing(gpui::ease_in_out)
        } else if let Some(config) = self.spring {
            let (duration, easing) = spring_curve(config);
            Animation::new(duration).with_easing(easing)
        } else {
            Animation::new(self.duration).with_easing(ease_out)
        };
        animations.push(movement);
        animations
    }
}
