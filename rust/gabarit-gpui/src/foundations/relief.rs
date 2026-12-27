use gpui::{
    App, BoxShadow, Div, Hsla, ParentElement, Pixels, SharedString, Stateful, Styled, div,
    linear_color_stop, linear_gradient, prelude::*, px,
};

use crate::glass::{GGlassDensity, GMaterial, glass_on};
use crate::theme::{ActiveTheme, alpha, mix, white};
use crate::tokens::shadows;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GPointer {
    Hover,
    Pressed,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Live {
    pub group: &'static str,
    pub forced: Option<GPointer>,
    pub enabled: bool,
}

impl Live {
    pub fn new(group: &'static str, forced: Option<GPointer>, enabled: bool) -> Self {
        Live {
            group,
            forced,
            enabled,
        }
    }

    pub fn hovered(&self) -> bool {
        self.enabled && self.forced.is_some()
    }

    pub fn pressed(&self) -> bool {
        self.enabled && self.forced == Some(GPointer::Pressed)
    }

    pub fn follows(&self) -> bool {
        self.enabled && self.forced.is_none()
    }

    fn layer(&self, id: &'static str, element: Div, hovered: f32, pressed: f32) -> Stateful<Div> {
        let element = element.id(id);
        if self.follows() {
            let group = SharedString::new_static(self.group);
            element
                .opacity(0.)
                .group_hover(group.clone(), move |style| style.opacity(hovered))
                .group_active(group, move |style| style.opacity(pressed))
        } else if self.pressed() {
            element.opacity(pressed)
        } else if self.hovered() {
            element.opacity(hovered)
        } else {
            element.opacity(0.)
        }
    }
}

pub(crate) fn overlay(radius: Pixels) -> Div {
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .rounded(radius)
}

/// The veils of a pressable control, on its own ground: under the pointer, then held down.
pub(crate) fn pressable<E: ParentElement>(
    element: E,
    radius: Pixels,
    on_ink: bool,
    live: Live,
    cx: &App,
) -> E {
    let ink = cx.theme().colors.ink;
    let veil = |opacity: f32| {
        if on_ink {
            white(opacity * 1.5)
        } else {
            alpha(Hsla { a: 1., ..ink }, opacity)
        }
    };
    element
        .child(live.layer("g-hovered", overlay(radius).bg(veil(0.06)), 1.0, 0.0))
        .child(live.layer("g-pressed", overlay(radius).bg(veil(0.12)), 0.0, 1.0))
}

pub fn card(radius: Pixels, cx: &App) -> Div {
    glass_on(
        div(),
        GMaterial::content(GGlassDensity::Regular),
        radius,
        cx,
    )
}

pub(crate) fn nested_card(radius: Pixels, cx: &App) -> Div {
    glass_on(
        div(),
        GMaterial::content(GGlassDensity::Regular).nested(),
        radius,
        cx,
    )
}

pub fn rim(radius: f32, color: Hsla) -> Div {
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .rounded(px(radius))
        .border_1()
        .border_color(color)
}

pub fn halo(color: Hsla, radius: f32) -> BoxShadow {
    BoxShadow::new(px(0.), px(0.), color).blur_radius(px(radius))
}

pub fn lit_by<E: Styled>(element: E, color: Hsla) -> E {
    element.shadow(vec![
        BoxShadow::new(px(0.), px(4.), alpha(color, 0.45)).blur_radius(px(16.)),
    ])
}

pub(crate) fn floating_shadow() -> Vec<BoxShadow> {
    let floating = shadows::FLOATING;
    vec![
        BoxShadow::new(
            px(floating.x),
            px(floating.y),
            crate::theme::hsla(floating.color),
        )
        .blur_radius(px(floating.radius)),
    ]
}

pub fn page_ground(cx: &App) -> Div {
    div().relative().child(
        crate::ground::layer(
            crate::ground::GGroundPaint::of(cx),
            crate::ground::GBackdrop::Sharp,
            gpui::Corners::default(),
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full(),
    )
}

pub(crate) fn knob(size: Pixels) -> Div {
    div().size(size).rounded_full().bg(linear_gradient(
        180.0,
        linear_color_stop(white(1.0), 0.0),
        linear_color_stop(gpui::rgb(0xEDEDED), 1.0),
    ))
}

// GPUI takes one ground per element: a veil is mixed into it.
pub fn over(base: Hsla, veil: Hsla) -> Hsla {
    mix(base, Hsla { a: 1.0, ..veil }, veil.a)
}
