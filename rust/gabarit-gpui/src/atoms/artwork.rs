use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use gpui::{
    AnyElement, App, Hsla, Image, ImageFormat, ImageSource, IntoElement, ObjectFit, ParentElement,
    RenderOnce, StyleRefinement, Styled, StyledImage, Window, div, hsla, img, linear_color_stop,
    linear_gradient, prelude::*, px,
};

use crate::assets::icon;
use crate::corners::rounded_image;
use crate::relief;
use crate::theme::ActiveTheme;

#[derive(IntoElement)]
pub struct GArtwork {
    size: f32,
    icon: &'static str,
    radius: f32,
    tint: Option<Hsla>,
    rim: Option<Hsla>,
    picture: Option<ImageSource>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl GArtwork {
    pub fn new(size: f32, icon: &'static str) -> Self {
        GArtwork {
            size,
            icon,
            radius: (size * 0.1).max(4.),
            tint: None,
            rim: None,
            picture: None,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    pub fn round(mut self, round: bool) -> Self {
        if round {
            self.radius = self.size / 2.;
        }
        self
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    pub fn tint(mut self, tint: Option<Hsla>) -> Self {
        self.tint = tint;
        self
    }

    pub fn rim(mut self, rim: Option<Hsla>) -> Self {
        self.rim = rim;
        self
    }

    pub fn picture(mut self, picture: Option<impl Into<ImageSource>>) -> Self {
        self.picture = picture.map(Into::into);
        self
    }
}

impl ParentElement for GArtwork {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for GArtwork {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

pub fn shades(base: Hsla) -> (Hsla, Hsla) {
    (
        hsla(
            base.h,
            (base.s * 0.85).min(1.),
            (base.l + 0.14).min(0.82),
            1.,
        ),
        hsla((base.h + 0.04) % 1., base.s, base.l * 0.55, 1.),
    )
}

fn drawing(base: Hsla, size: f32) -> Arc<Image> {
    type Kept = HashMap<([u32; 3], u32), Arc<Image>>;
    thread_local! {
        static KEPT: RefCell<Kept> = RefCell::default();
    }
    let hex = |color: Hsla| {
        let gpui::Rgba { r, g, b, .. } = color.into();
        format!(
            "#{:02X}{:02X}{:02X}",
            (r * 255.).round() as u8,
            (g * 255.).round() as u8,
            (b * 255.).round() as u8
        )
    };
    let key = (
        [base.h.to_bits(), base.s.to_bits(), base.l.to_bits()],
        (size * 4.).round() as u32,
    );
    KEPT.with(|kept| {
        let mut kept = kept.borrow_mut();
        if kept.len() > 200 {
            kept.clear();
        }
        kept.entry(key)
            .or_insert_with(|| {
                let (light, dark) = shades(base);
                let svg = format!(
                    r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{w}" viewBox="0 0 {t} {t}"><defs><linearGradient id="d" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="{light}"/><stop offset="1" stop-color="{dark}"/></linearGradient></defs><rect width="{t}" height="{t}" fill="url(#d)"/><circle cx="{x1}" cy="{y1}" r="{r1}" fill="{gold}" fill-opacity="0.85"/><circle cx="{x2}" cy="{y2}" r="{r2}" fill="none" stroke="#FFFFFF" stroke-opacity="0.35" stroke-width="2"/></svg>"##,
                    t = size,
                    w = size * 2.,
                    light = hex(light),
                    dark = hex(dark),
                    gold = hex(hsla(0.12, 0.8, 0.62, 1.)),
                    x1 = size * 0.79,
                    y1 = size * 0.23,
                    r1 = size * 0.25,
                    x2 = size * 0.29,
                    y2 = size * 0.86,
                    r2 = size * 0.465 - 1.,
                );
                Arc::new(Image::from_bytes(ImageFormat::Svg, svg.into_bytes()))
            })
            .clone()
    })
}

impl RenderOnce for GArtwork {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let radius = self.radius;
        let mut frame = div()
            .relative()
            .flex_none()
            .size(px(self.size))
            .rounded(px(radius));
        frame = match self.tint {
            Some(tint) => {
                let (light, dark) = shades(tint);
                frame
                    .bg(linear_gradient(
                        135.,
                        linear_color_stop(light, 0.),
                        linear_color_stop(dark, 1.),
                    ))
                    .child(
                        img(drawing(tint, self.size))
                            .absolute()
                            .top_0()
                            .left_0()
                            .size_full()
                            .rounded(px(radius))
                            .object_fit(ObjectFit::Cover),
                    )
            }
            None => frame
                .flex()
                .items_center()
                .justify_center()
                .bg(colors.surface)
                .child(icon(self.icon, px(self.size * 0.35), colors.accent)),
        };
        let rim = self.rim.or(self.tint.is_none().then_some(colors.hairline));
        frame.style().refine(&self.style);
        frame
            .children(self.picture.map(|picture| {
                rounded_image(picture, radius)
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
            }))
            .children(rim.map(|color| relief::rim(radius, color)))
            .children(self.children)
    }
}
