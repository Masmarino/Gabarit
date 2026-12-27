use crate::motion;
use gpui::{AnimationExt, AnyElement, App, IntoElement, SharedString, Styled};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GGrow {
    Soft,
    Bouncy,
}

pub fn grown<E: Styled + IntoElement + 'static>(
    element: E,
    key: &str,
    grow: Option<GGrow>,
    size: impl Fn(E, f32) -> E + 'static,
    cx: &App,
) -> AnyElement {
    let Some(grow) = grow.filter(|_| !motion::reduced(cx)) else {
        return element.into_any_element();
    };
    let (spring, large) = match grow {
        GGrow::Soft => (motion::SNAPPY, 1.18),
        GGrow::Bouncy => (motion::BOUNCY, 1.08),
    };
    let (duration, curve) = motion::spring_curve(spring);
    element
        .with_animation(
            SharedString::from(format!("{key}-grown")),
            gpui::Animation::new(duration).with_easing(curve),
            move |element, t| size(element, 1. + (large - 1.) * t),
        )
        .into_any_element()
}
