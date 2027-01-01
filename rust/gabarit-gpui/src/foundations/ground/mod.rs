mod ink;
mod picture;

pub use ink::{ends, opaque_ink, seen, surface};
pub use picture::{draw, picture};

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use crate::motion::{self, GMotion, GMotionExt};
use crate::theme::{ActiveTheme, black};
use crate::title_bar::window_corners;
use crate::tokens::{GGlassKind, GGroundLight, GGroundMode, GGroundSpec, GRgba};
use gpui::{
    AnyElement, App, Bounds, Corners, Div, IntoElement, ParentElement, Pixels, RenderOnce,
    StyleRefinement, Styled, Window, canvas, div, point,
};

const AMBIENCE: &str = "ambience";

impl GGroundSpec {
    pub fn ambience(colours: &'static [GRgba], dark: bool) -> Self {
        GGroundSpec {
            name: AMBIENCE,
            mode: if dark {
                GGroundMode::Dark
            } else {
                GGroundMode::Light
            },
            kind: GGlassKind::Tinted,
            angle: 135.0,
            stops: &colours[..colours.len().min(4)],
            light: GGroundLight {
                color: colours[0],
                x: 0.12,
                y: 0.04,
                radius: 0.6,
                strength: 0.4,
            },
            glass: GRgba::hex(if dark { 0x161C24 } else { 0xFFFFFF }),
            ink: None,
            shade: None,
        }
    }

    pub fn corners(&self) -> Option<[GRgba; 4]> {
        let [a, b, c, rest @ ..] = self.stops else {
            return None;
        };
        if self.name != AMBIENCE {
            return None;
        }
        let last = rest.first().copied().unwrap_or_else(|| {
            let at = |x: f32, y: f32| x + (y - x) * 0.35;
            GRgba {
                red: at(c.red, b.red),
                green: at(c.green, b.green),
                blue: at(c.blue, b.blue),
                alpha: 1.0,
            }
        });
        Some([*a, *b, *c, last])
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GBackdrop {
    Sharp,
    Blurred,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GGroundPaint {
    pub spec: GGroundSpec,
    pub veil: GRgba,
}

impl GGroundPaint {
    pub fn of(cx: &App) -> Self {
        let theme = cx.theme();
        GGroundPaint {
            spec: theme.ground,
            veil: GRgba {
                alpha: theme.tone.veil,
                ..theme.ground.glass
            },
        }
    }

    pub fn key(&self) -> u64 {
        let mut hasher = DefaultHasher::new();
        let spec = &self.spec;
        let colour = |c: GRgba, h: &mut DefaultHasher| {
            [c.red, c.green, c.blue, c.alpha]
                .iter()
                .for_each(|v| v.to_bits().hash(h))
        };
        spec.name.hash(&mut hasher);
        spec.angle.to_bits().hash(&mut hasher);
        spec.stops.iter().for_each(|s| colour(*s, &mut hasher));
        colour(spec.light.color, &mut hasher);
        [
            spec.light.x,
            spec.light.y,
            spec.light.radius,
            spec.light.strength,
        ]
        .iter()
        .for_each(|v| v.to_bits().hash(&mut hasher));
        colour(self.veil, &mut hasher);
        hasher.finish()
    }
}

pub fn paint_backdrop(
    ground: &GGroundPaint,
    backdrop: GBackdrop,
    bounds: Bounds<Pixels>,
    corners: Corners<Pixels>,
    window: &mut Window,
) {
    let viewport = window.viewport_size();
    let image = picture(ground, backdrop, viewport);
    let whole = Bounds::new(point(Pixels::ZERO, Pixels::ZERO), viewport);
    let corners = corners.clamp_radii_for_quad_size(bounds.size);
    window
        .paint_image(bounds, whole, corners, image, 0, false)
        .ok();
}

pub(crate) fn layer(
    ground: GGroundPaint,
    backdrop: GBackdrop,
    corners: Corners<Pixels>,
) -> gpui::Canvas<()> {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| paint_backdrop(&ground, backdrop, bounds, corners, window),
    )
}

#[derive(IntoElement)]
pub struct GGround {
    base: Div,
    children: Vec<AnyElement>,
    corners: Corners<Pixels>,
}

impl GGround {
    pub fn new() -> Self {
        GGround {
            base: div(),
            children: Vec::new(),
            corners: Corners::default(),
        }
    }

    pub fn corners(mut self, corners: Corners<Pixels>) -> Self {
        self.corners = corners;
        self
    }
}

impl Default for GGround {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for GGround {
    fn style(&mut self) -> &mut StyleRefinement {
        self.base.style()
    }
}

impl ParentElement for GGround {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements)
    }
}

impl RenderOnce for GGround {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let current = GGroundPaint::of(cx);
        let key = current.key();
        let state = window.use_keyed_state("g-ground", cx, |_, _| (current, None::<GGroundPaint>));
        let (shown, previous) = *state.read(cx);
        let previous = if shown.key() != key {
            state.update(cx, |state, _| *state = (current, Some(shown)));
            Some(shown)
        } else {
            previous
        };
        let corners = self.corners;
        let fill = |element: gpui::Canvas<()>| element.absolute().top_0().left_0().size_full();
        // No `relative()`: it would undo an `absolute()` the caller laid on it.
        self.base
            .rounded_tl(corners.top_left)
            .rounded_tr(corners.top_right)
            .rounded_bl(corners.bottom_left)
            .rounded_br(corners.bottom_right)
            .children(previous.map(|previous| fill(layer(previous, GBackdrop::Sharp, corners))))
            .child(
                fill(layer(current, GBackdrop::Sharp, corners)).g_enter_on_change(
                    "g-ground-in",
                    key,
                    GMotion::ground(),
                    window,
                    cx,
                ),
            )
            .children(self.children)
    }
}

pub fn window_ground(corners: Corners<Pixels>) -> GGround {
    GGround::new()
        .corners(corners)
        .absolute()
        .top_0()
        .left_0()
        .size_full()
}

pub(crate) fn sheet_veil(
    id: gpui::ElementId,
    closing: bool,
    window: &Window,
    cx: &App,
) -> AnyElement {
    let corners = window_corners(window);
    let (blur, night) = if cx.theme().is_dark() {
        (0.88, 0.30)
    } else {
        (0.86, 0.12)
    };
    let full = || div().absolute().top_0().left_0().size_full();
    let veil = full()
        // A canvas does not carry its opacity to what it paints: a `div` around it does.
        .child(
            full().opacity(blur).child(
                layer(GGroundPaint::of(cx), GBackdrop::Blurred, corners)
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full(),
            ),
        )
        .child(crate::corners::GCorners::corners(full(), corners).bg(black(night)));
    if closing {
        veil.g_exit(id, GMotion::fade().duration(motion::QUICK), cx)
            .into_any_element()
    } else {
        veil.g_enter(id, GMotion::fade().on_spring(motion::SPRING), cx)
            .into_any_element()
    }
}
