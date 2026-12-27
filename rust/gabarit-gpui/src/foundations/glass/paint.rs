use gpui::{App, BorderStyle, Bounds, Corners, Pixels, Window, fill, outline};

use super::ink::press_light;
use super::material::GMaterial;
use crate::theme::white;
use crate::tokens::glass;

pub(super) fn paint_glass(
    material: GMaterial,
    radius: Pixels,
    light: f32,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &App,
) {
    let corners = Corners::all(radius).clamp_radii_for_quad_size(bounds.size);
    let light = light.clamp(0., 1.);
    let tinted = matches!(material, GMaterial::Tinted { .. });
    let strength = match light {
        ..=0.001 => 0.,
        _ if tinted => glass::CONTROL_PRESS_LIGHT,
        _ => press_light(cx),
    };
    let press =
        (strength > 0.).then(|| fill(bounds, white(strength * light)).corner_radii(corners));
    let tint = fill(bounds, material.tint(cx)).corner_radii(corners);
    // The light of a press lies under a tint, whose text keeps its contrast.
    let (under, over) = if tinted { (press, None) } else { (None, press) };
    for quad in under.into_iter().chain([tint]).chain(over) {
        window.paint_quad(quad);
    }
    if let Some(line) = material.line(cx) {
        window.paint_quad(outline(bounds, line, BorderStyle::Solid).corner_radii(corners));
    }
}
