use gpui::{
    AnyElement, App, BoxShadow, Div, Hsla, IntoElement, ParentElement, RenderOnce, SharedString,
    Stateful, Styled, Window, div, prelude::*, px,
};

use crate::assets::icon;
use crate::atoms::tip::{GSide, GTip};
use crate::glass::{self, GGlassDensity, GMaterial, glass_layer};
use crate::hover::GHoverBox;
use crate::motion::{GMotion, GMotionExt};
use crate::relief;
use crate::theme::{ActiveTheme, alpha, black, mix};
use crate::tokens::radius;
use crate::zoom::scaled;

pub fn floating_bubble(
    id: impl Into<SharedString>,
    size: f32,
    docked: Option<f32>,
    cx: &App,
) -> Stateful<Div> {
    let glass = match docked {
        Some(radius) => glass::panel_on(div().relative(), glass::controls_material(cx), radius, cx)
            .rounded(px(radius))
            .hovered_box(px(radius), cx),
        None => {
            glass::panel(GMaterial::liquid(), radius::FULL, cx).hovered_box(px(radius::FULL), cx)
        }
    };
    glass
        .id(id.into())
        .flex()
        .items_center()
        .justify_center()
        .size(px(size))
}

#[derive(IntoElement)]
pub struct GDropDisc {
    id: SharedString,
    center: (f32, f32),
    icon: SharedString,
    near: bool,
    tint: Option<Hsla>,
}

impl GDropDisc {
    pub fn new(id: impl Into<SharedString>, x: f32, y: f32) -> Self {
        GDropDisc {
            id: id.into(),
            center: (x, y),
            icon: "x-bold".into(),
            near: false,
            tint: None,
        }
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = icon.into();
        self
    }

    pub fn near(mut self, near: bool) -> Self {
        self.near = near;
        self
    }

    pub fn tint(mut self, tint: impl Into<Hsla>) -> Self {
        self.tint = Some(tint.into());
        self
    }
}

impl RenderOnce for GDropDisc {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let tint = self.tint.unwrap_or(colors.accent);
        let (size, icon_size) = if self.near { (80., 24.) } else { (60., 19.) };
        let (ground, edge, ink) = if self.near {
            (mix(colors.surface, tint, 0.16), alpha(tint, 0.7), tint)
        } else {
            (colors.surface, colors.hairline, colors.text_primary)
        };
        let entrance = SharedString::from(format!("{}-entrance", self.id));
        div()
            .absolute()
            .left(px(self.center.0 - size / 2.))
            .top(px(self.center.1 - size / 2.))
            .child(
                div()
                    .id(self.id)
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(size))
                    .rounded_full()
                    .bg(ground)
                    .border_1()
                    .border_color(edge)
                    .shadow(relief::floating_shadow())
                    .child(icon(&self.icon, px(icon_size), ink))
                    .g_enter(entrance, GMotion::slide(0., 30.), cx),
            )
    }
}

#[derive(IntoElement)]
pub struct GPointedPanel {
    id: SharedString,
    width: f32,
    height: f32,
    side: GSide,
    at: f32,
    point: (f32, f32),
    high: bool,
    radius: f32,
    scale: f32,
    children: Vec<AnyElement>,
}

impl GPointedPanel {
    pub fn new(id: impl Into<SharedString>, width: f32, height: f32) -> Self {
        GPointedPanel {
            id: id.into(),
            width,
            height,
            side: GSide::Left,
            at: height / 2.,
            point: (10., 20.),
            high: false,
            radius: radius::XXL,
            scale: 1.,
            children: Vec::new(),
        }
    }

    pub fn point(mut self, side: GSide, at: f32) -> Self {
        self.side = side;
        self.at = at;
        self
    }

    pub fn high(mut self) -> Self {
        self.high = true;
        self
    }

    pub fn point_size(mut self, length: f32, foot: f32) -> Self {
        self.point = (length, foot);
        self
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }
}

impl ParentElement for GPointedPanel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for GPointedPanel {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = scaled(self.scale);
        let theme = cx.theme();
        let (length, foot) = self.point;
        let (width, height) = (
            self.width + if self.side.is_across() { length } else { 0. },
            self.height + if self.side.is_across() { 0. } else { length },
        );
        let (left, top, end) = match self.side {
            GSide::Left => (length, 0., (0., self.at)),
            GSide::Right => (0., 0., (width, self.at)),
            GSide::Top => (0., length, (self.at, 0.)),
            GSide::Bottom => (0., 0., (self.at, height)),
        };
        let shadow = if self.high {
            let dark = theme.is_dark();
            vec![
                BoxShadow::new(px(0.), k(10.), black(if dark { 0.5 } else { 0.2 }))
                    .blur_radius(k(28.)),
                BoxShadow::new(px(0.), k(1.), black(if dark { 0.3 } else { 0.06 }))
                    .blur_radius(k(3.)),
            ]
        } else {
            vec![BoxShadow::new(px(0.), k(4.), black(0.14)).blur_radius(k(7.))]
        };
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .child(
                div()
                    .id(self.id)
                    .occlude()
                    .absolute()
                    .top(k(top))
                    .left(k(left))
                    .w(k(self.width))
                    .h(k(self.height))
                    .flex()
                    .flex_col()
                    .rounded(k(self.radius))
                    .shadow(shadow)
                    .child(glass_layer(
                        GMaterial::content(GGlassDensity::Thick),
                        k(self.radius),
                    ))
                    .children(self.children),
            )
            .child(GTip::new(self.side, k(end.0), k(end.1)).size(k(length + 1.), k(foot)))
    }
}
