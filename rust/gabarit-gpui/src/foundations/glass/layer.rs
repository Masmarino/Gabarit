use gpui::{
    AnimationPhase, AnyElement, App, Div, ElementId, Hsla, IntoElement, ParentElement, Pixels,
    Styled, canvas, div, px, relative,
};

use super::material::{GGlassDensity, GMaterial};
use super::paint::paint_glass;
use crate::ground;
use crate::motion;
use crate::theme::{ActiveTheme, hsla, mix};
use crate::tokens::{GGlassKind, glass, radius};

/// Between a card's corners and a full capsule, a control takes the controls' own radius.
pub(crate) fn control_radius(radius: Pixels) -> Pixels {
    if radius > px(radius::GLASS) && radius < px(radius::FULL) {
        px(radius::PILL)
    } else {
        radius
    }
}

pub(crate) fn glass_layer(material: GMaterial, radius: Pixels) -> impl IntoElement {
    let radius = control_radius(radius);
    canvas(
        |_, _, _| {},
        move |bounds, _, window, cx| paint_glass(material, radius, 0., bounds, window, cx),
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

pub(crate) fn control_glass(
    id: impl Into<ElementId>,
    material: GMaterial,
    radius: Pixels,
    pressed: bool,
    cx: &App,
) -> AnyElement {
    let growth = if cx.theme().reduce_motion {
        0.
    } else {
        (glass::CONTROL_PRESS_SCALE - 1.) / 2.
    };
    motion::spring_to(
        div().absolute().rounded(radius),
        id.into(),
        motion::BOUNCY,
        pressed,
        cx,
        move |layer, AnimationPhase(progress)| {
            let outset = relative(-growth * progress.max(-0.25));
            layer
                .top(outset)
                .bottom(outset)
                .left(outset)
                .right(outset)
                .child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, cx| {
                            paint_glass(material, radius, progress, bounds, window, cx)
                        },
                    )
                    .size_full(),
                )
        },
    )
    .into_any_element()
}

pub(crate) fn thick_ground(cx: &App) -> Hsla {
    let theme = cx.theme();
    let glass = theme.colors.glass_thick;
    Hsla {
        a: 1.,
        ..mix(hsla(theme.ground.stops[0]), glass, glass.a)
    }
}

pub fn glass_on(base: Div, material: GMaterial, radius: Pixels, _cx: &App) -> Div {
    let radius = control_radius(radius);
    // No `relative()`: it would undo an `absolute()` the caller laid on it.
    base.rounded(radius).child(glass_layer(material, radius))
}

pub fn panel(material: GMaterial, radius: f32, cx: &App) -> Div {
    panel_on(div().relative(), material, radius, cx)
}

pub fn regular_panel(cx: &App) -> Div {
    panel(
        GMaterial::content(GGlassDensity::Regular),
        radius::GLASS,
        cx,
    )
}

/// A panel whose content scrolls: what goes past its edges is cut inside its line, never over it.
pub fn framed_panel(content: impl IntoElement, cx: &App) -> Div {
    regular_panel(cx)
        .p(px(1.))
        .child(div().size_full().overflow_hidden().child(content))
}

pub fn panel_on(base: Div, material: GMaterial, radius: f32, cx: &App) -> Div {
    glass_on(base, material, px(radius), cx).text_color(cx.theme().colors.ink)
}

pub fn controls_material(cx: &App) -> GMaterial {
    if cx.theme().ground.kind == GGlassKind::Light {
        GMaterial::liquid()
    } else {
        GMaterial::liquid().nested()
    }
}

pub fn opaque(density: GGlassDensity, cx: &App) -> u32 {
    let colors = &cx.theme().colors;
    let glass = match density {
        GGlassDensity::Thin => colors.glass_thin,
        GGlassDensity::Regular => colors.glass_regular,
        GGlassDensity::Thick => colors.glass_thick,
    };
    ground::opaque_ink(glass, ground::surface(cx))
}

pub fn selection_layer(radius: Pixels) -> impl IntoElement {
    glass_layer(GMaterial::Selected, radius)
}
