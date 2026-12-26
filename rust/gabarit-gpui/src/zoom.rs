//! The zoom of a popover (5.2), from its tip, like `NSPopover`. GPUI does not scale a block: during the animation each
//! length and text is multiplied by [`scaled`], and Gabarit's buttons are drawn by [`scaled_button`].

use std::time::{Duration, Instant};

use crate::theme::{ActiveTheme, alpha, black, white};
use crate::tokens::{GTextStyle, LINE_HEIGHT, opacity, radius, shadows, text};
use gpui::{
    App, Div, FontWeight, ParentElement, Pixels, SharedString, Styled, Window, div,
    linear_color_stop, linear_gradient, point, prelude::*, px,
};

use crate::assets::icon;

/// The scale the zoom starts from, and ends at when it closes (the Mac's popover).
pub const START_SCALE: f32 = 0.2;
/// The opening's spring: the Mac's popover reaches its size in 0.15 s, overshoots by 1.5 %, rests at 0.3 s.
pub const OPENING: gpui::SpringConfig = crate::motion::spring(0.2, 0.8);

/// Where the zoom is: the scale of the whole popover around its tip, its opacity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GZoom {
    pub scale: f32,
    pub opacity: f32,
}

impl GZoom {
    /// At rest: its size, opaque.
    pub const RESTING: GZoom = GZoom {
        scale: 1.,
        opacity: 1.,
    };

    /// `e`: how far it is (0: closed, 1: open; the spring overshoots a little). The fade takes the first half of the
    /// opening (the last of the closing); with less motion, nothing grows.
    pub fn at(e: f32, reduced: bool) -> GZoom {
        if reduced {
            return GZoom {
                scale: 1.,
                opacity: e.clamp(0., 1.),
            };
        }
        GZoom {
            scale: START_SCALE + (1. - START_SCALE) * e,
            opacity: (e / 0.5).clamp(0., 1.),
        }
    }

    /// Where the top left corner goes (from a popover at its full size) for its tip, at `tip` in it, to stay still.
    pub fn offset(&self, tip: (f32, f32)) -> (Pixels, Pixels) {
        (px(tip.0 * (1. - self.scale)), px(tip.1 * (1. - self.scale)))
    }
}

/// The lengths at `scale`: `scaled(scale)(v)` is `px(v × scale)`.
pub fn scaled(scale: f32) -> impl Fn(f32) -> Pixels + Copy {
    move |v| px(v * scale)
}

/// How far the zoom is after `elapsed`, opening (the spring, or a short fade with less motion) or closing; and whether
/// it is over.
pub fn progress(elapsed: Duration, closed: bool, reduced: bool) -> (f32, bool) {
    use crate::motion::{EXIT, REDUCED};
    let share =
        |duration: Duration| (elapsed.as_secs_f32() / duration.as_secs_f32().max(0.001)).min(1.);
    match (closed, reduced) {
        (true, true) => {
            let t = share(REDUCED);
            (1. - t, t >= 1.)
        }
        (true, false) => {
            let t = share(EXIT);
            (1. - gpui::ease_in_out(t), t >= 1.)
        }
        (false, true) => {
            let t = share(REDUCED);
            (t, t >= 1.)
        }
        (false, false) => {
            let (duration, curve) = crate::motion::spring_curve(OPENING);
            let t = share(duration);
            (curve(t), t >= 1.)
        }
    }
}

/// A zoom's clock: the start of the opening (the first image drawn), then of the closing, on GPUI's clock.
#[derive(Default)]
pub struct GZoomClock {
    opened: Option<Instant>,
    closed: Option<Instant>,
}

impl GZoomClock {
    /// Opened again (even while it closes): the zoom starts from the tip at the next image.
    pub fn open(&mut self) {
        self.opened = None;
        self.closed = None;
    }

    /// It closes: the zoom goes back to the tip (once).
    pub fn close(&mut self, cx: &App) {
        if self.closed.is_none() {
            self.closed = Some(cx.background_executor().now());
        }
    }

    pub fn closing(&self) -> bool {
        self.closed.is_some()
    }

    /// Where the zoom is; while it moves, the window draws every image. Open, it rests at the scale 1 exactly, and
    /// nothing is drawn again.
    pub fn zoom(&mut self, window: &mut Window, cx: &App) -> GZoom {
        let now = cx.background_executor().now();
        let reduced = crate::motion::reduced(cx);
        let opened = *self.opened.get_or_insert(now);
        let (e, over) = match self.closed {
            Some(start) => progress(now.saturating_duration_since(start), true, reduced),
            None => progress(now.saturating_duration_since(opened), false, reduced),
        };
        if !over {
            window.request_animation_frame();
        } else if self.closed.is_none() {
            return GZoom::RESTING;
        }
        GZoom::at(e, reduced)
    }
}

/// The texts at the zoom's scale: Gabarit's style, its size and its line height multiplied by `scale`.
pub trait GScaledText: Styled + Sized {
    fn g_text_at(self, scale: f32, style: GTextStyle) -> Self {
        self.font_family(SharedString::new_static(crate::theme::family(style.family)))
            .font_weight(crate::theme::weight(style.weight))
            .text_size(px(style.desktop * scale))
            .line_height(px(style.desktop * LINE_HEIGHT * scale))
    }
}

impl<T: Styled> GScaledText for T {}

/// A `GButton` at rest, drawn at `scale` during the zoom, compact (`height`: `metrics::BUTTON`) or not
/// (`metrics::REGULAR`).
pub fn scaled_button(
    label: impl Into<SharedString>,
    name: Option<&'static str>,
    primary: bool,
    disabled: bool,
    height: f32,
    scale: f32,
    cx: &App,
) -> Div {
    let k = scaled(scale);
    let colors = cx.theme().colors;
    let (ground, ink) = if primary {
        (colors.primary, colors.on_primary)
    } else {
        (alpha(colors.hover, 0.), colors.text_secondary)
    };
    let shape = k(radius::SM);
    let layer = || div().absolute().top_0().left_0().size_full().rounded(shape);
    let relief = shadows::RAISED;
    div()
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .gap(k(6.))
        .h(k(height))
        .px(k(12.))
        .rounded(shape)
        .bg(ground)
        .g_text_at(scale, text::BODY)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(ink)
        .whitespace_nowrap()
        .when(disabled, |d| d.opacity(opacity::DISABLED))
        // A plain button has neither border nor relief, like the real one (`GButton::plain`).
        .when(primary, |d| {
            d.shadow(vec![gpui::BoxShadow {
                color: colors.relief_shadow,
                offset: point(k(relief.x), k(relief.y)),
                blur_radius: k(relief.radius),
                spread_radius: px(0.),
                inset: false,
            }])
            .child(layer().bg(linear_gradient(
                180.,
                linear_color_stop(white(0.07), 0.),
                linear_color_stop(white(0.), 0.5),
            )))
            .child(layer().bg(linear_gradient(
                180.,
                linear_color_stop(black(0.), 0.5),
                linear_color_stop(black(0.04), 1.),
            )))
            .child(layer().border_t(k(1.)).border_color(white(0.2)))
            .child(layer().border_b(k(1.)).border_color(colors.relief_shade))
        })
        .children(name.map(|s| icon(s, k(14.), ink)))
        .child(div().relative().child(label.into()))
}

#[cfg(test)]
mod tests {
    use super::{GZoom, START_SCALE, progress};
    use std::time::Duration;

    #[test]
    fn the_zoom_starts_from_the_tip_and_rests() {
        // Opening: from 0.2, transparent, to its size.
        let (e, over) = progress(Duration::ZERO, false, false);
        assert!(!over);
        let start = GZoom::at(e, false);
        assert!(
            (start.scale - START_SCALE).abs() < 1e-3 && start.opacity == 0.,
            "{start:?}"
        );
        let (e, over) = progress(Duration::from_millis(60), false, false);
        let quarter = GZoom::at(e, false);
        assert!(
            !over && quarter.scale > START_SCALE && quarter.opacity > 0.,
            "{quarter:?}"
        );
        let (e, over) = progress(Duration::from_secs(2), false, false);
        let open = GZoom::at(e, false);
        assert!(
            over && [open.scale, open.opacity]
                .iter()
                .all(|v| (v - 1.).abs() < 1e-4),
            "{open:?}"
        );
        // Closing: in 0.16 s, down to 0.2.
        let (e, over) = progress(Duration::from_millis(80), true, false);
        let middle = GZoom::at(e, false);
        assert!(
            !over && middle.scale > START_SCALE && middle.scale < 1.,
            "{middle:?}"
        );
        let (e, over) = progress(Duration::from_millis(400), true, false);
        assert!(over && (GZoom::at(e, false).scale - START_SCALE).abs() < 1e-3);
        // Less motion: nothing grows, a fade.
        let (e, _) = progress(Duration::from_millis(60), false, true);
        let fade = GZoom::at(e, true);
        assert!(
            fade.scale == 1. && fade.opacity > 0. && fade.opacity < 1.,
            "{fade:?}"
        );
    }

    #[test]
    fn the_tip_stays_still() {
        // At the scale 0.5, a tip at (400, 100): the popover goes to (200, 50), its tip falls back in place.
        let z = GZoom {
            scale: 0.5,
            opacity: 1.,
        };
        let (x, y) = z.offset((400., 100.));
        assert_eq!((f32::from(x), f32::from(y)), (200., 50.));
        assert_eq!(f32::from(x) + f32::from(super::scaled(z.scale)(400.)), 400.);
        assert_eq!(
            GZoom::RESTING.offset((400., 100.)),
            (gpui::px(0.), gpui::px(0.))
        );
    }
}
