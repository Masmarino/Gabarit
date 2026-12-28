use super::spec::{GMotion, NORMAL, REDUCED, ease_out, reduced};
use gpui::{
    Animation, AnimationElement, AnimationExt, App, ElementId, IntoElement, Pixels,
    SpringAnimation, SpringConfig, SpringTarget, Styled, Window, px,
};
use std::sync::Arc;
use std::time::{Duration, Instant};

fn place<E: Styled>(element: E, motion: GMotion, reduced: bool, t: f32, fade_speed: f32) -> E {
    let shown = if reduced { t } else { t * fade_speed };
    let element = element.opacity(shown.clamp(0., 1.));
    if reduced || motion.offset == (0., 0.) {
        return element;
    }
    let rest = 1. - t;
    element
        .relative()
        .left(px(motion.offset.0 * rest))
        .top(px(motion.offset.1 * rest))
}

pub trait GMotionExt: Styled + IntoElement + Sized + 'static {
    fn g_enter(
        self,
        id: impl Into<ElementId>,
        motion: GMotion,
        cx: &App,
    ) -> AnimationElement<Self> {
        let reduced = reduced(cx);
        let animations = motion.animations(reduced, false);
        let last = animations.len() - 1;
        self.with_animations(id, animations, move |element, index, t| {
            place(
                element,
                motion,
                reduced,
                if index < last { 0. } else { t },
                1.5,
            )
        })
    }

    fn g_exit(self, id: impl Into<ElementId>, motion: GMotion, cx: &App) -> AnimationElement<Self> {
        let reduced = reduced(cx);
        let motion = GMotion {
            delay: Duration::ZERO,
            ..motion
        };
        self.with_animations(
            id,
            motion.animations(reduced, true),
            move |element, _, t| place(element, motion, reduced, 1. - t, 1.),
        )
    }

    /// Enters, then leaves, under one identity: what is inside keeps its state when it leaves.
    fn g_presence(
        self,
        id: impl Into<ElementId>,
        leaving: bool,
        enter: GMotion,
        exit: GMotion,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let clock = window.use_keyed_state(id.into(), cx, |_, _| (leaving, Instant::now()));
        if clock.read(cx).0 != leaving {
            clock.update(cx, |clock, _| *clock = (leaving, Instant::now()));
        }
        let since = clock.read(cx).1.elapsed();
        let reduced = reduced(cx);
        let motion = if leaving { exit } else { enter };
        let (t, running) = motion.progress(since, reduced, leaving);
        if running {
            window.request_animation_frame();
        }
        if leaving {
            place(self, motion, reduced, 1. - t, 1.)
        } else {
            place(self, motion, reduced, t, 1.5)
        }
    }

    fn g_enter_on_change(
        self,
        id: impl Into<ElementId>,
        value: u64,
        motion: GMotion,
        window: &mut Window,
        cx: &mut App,
    ) -> gpui::AnyElement {
        let id: ElementId = id.into();
        let seen = window.use_keyed_state(
            ElementId::NamedChild(Arc::new(id.clone()), "g-last-value".into()),
            cx,
            |_, _| (value, false),
        );
        let (last, changed) = *seen.read(cx);
        let changed = changed || last != value;
        if last != value {
            seen.update(cx, |seen, _| *seen = (value, true));
        }
        if changed {
            self.g_enter(
                ElementId::NamedChild(Arc::new(id), value.to_string().into()),
                motion,
                cx,
            )
            .into_any_element()
        } else {
            self.into_any_element()
        }
    }

    fn g_collapse(
        self,
        id: impl Into<ElementId>,
        height: Pixels,
        cx: &App,
    ) -> AnimationElement<Self> {
        let reduced = reduced(cx);
        let duration = if reduced { REDUCED } else { NORMAL };
        self.with_animation(
            id,
            Animation::new(duration).with_easing(gpui::ease_in_out),
            move |element, t| {
                let element = element
                    .overflow_hidden()
                    .opacity((1. - t * 1.6).clamp(0., 1.));
                if reduced && t < 1. {
                    element.h(height)
                } else {
                    element.h(height * (1. - t))
                }
            },
        )
    }

    fn g_unfold(
        self,
        id: impl Into<ElementId>,
        height: Pixels,
        cx: &App,
    ) -> AnimationElement<Self> {
        let reduced = reduced(cx);
        let duration = if reduced { REDUCED } else { NORMAL };
        self.with_animation(
            id,
            Animation::new(duration).with_easing(ease_out),
            move |element, t| {
                let element = element
                    .overflow_hidden()
                    .opacity(((t - 0.3) / 0.7).clamp(0., 1.));
                if reduced || t >= 1. {
                    element
                } else {
                    element.h(height * t)
                }
            },
        )
    }
}

impl<E: Styled + IntoElement + 'static> GMotionExt for E {}

pub fn spring_to<E, T>(
    element: E,
    id: impl Into<ElementId>,
    config: SpringConfig,
    target: T,
    cx: &App,
    animator: impl FnOnce(E, T::Output) -> E + 'static,
) -> gpui::SpringAnimationElement<E>
where
    E: IntoElement + 'static,
    T: SpringTarget,
    T::Output: 'static,
{
    let playback = if reduced(cx) {
        gpui::SpringPlayback::Completed
    } else {
        gpui::SpringPlayback::Running
    };
    element.with_spring(
        id,
        SpringAnimation::new(config).to(target).playback(playback),
        animator,
    )
}
