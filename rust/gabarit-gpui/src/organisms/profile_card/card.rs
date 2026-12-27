use super::{BANNER, PICTURE, PICTURE_LEFT, PICTURE_TOP, RADIUS};
use crate::assets::icon;
use crate::hover::GHover;
use crate::motion::{GMotion, GMotionExt};
use crate::theme::{alpha, black, white};
use crate::tokens::text;
use crate::zoom::{GScaledText, scaled};
use gpui::{
    AnyElement, App, BoxShadow, ElementId, Hsla, ImageSource, IntoElement, ObjectFit,
    ParentElement, Pixels, RenderOnce, SharedString, Styled, StyledImage, Window, div, img,
    linear_color_stop, linear_gradient, prelude::*, px,
};

#[derive(Clone, Copy)]
pub enum GProfileGround {
    Plain {
        surface: Hsla,
        tint: Hsla,
    },
    Themed {
        top: Hsla,
        bottom: Hsla,
        veil: Hsla,
        light: Hsla,
        seam: Hsla,
    },
}

pub enum GProfileMark {
    Presence(SharedString, Hsla),
    Icon(&'static str, Hsla),
}

#[derive(IntoElement)]
pub struct GProfileCard {
    id: SharedString,
    width: f32,
    scale: f32,
    ground: GProfileGround,
    dark: bool,
    ink: Option<Hsla>,
    max_height: f32,
    offset: (Pixels, Pixels),
    opacity: f32,
    banner: Option<ImageSource>,
    menu: Option<AnyElement>,
    picture: Option<AnyElement>,
    ring: Hsla,
    surface: Hsla,
    mark: Option<GProfileMark>,
    over_picture: Vec<AnyElement>,
    overlay: Vec<AnyElement>,
    edge: Option<Hsla>,
    children: Vec<AnyElement>,
}

impl GProfileCard {
    pub fn new(
        id: impl Into<SharedString>,
        width: f32,
        scale: f32,
        ground: GProfileGround,
        surface: impl Into<Hsla>,
    ) -> Self {
        let surface = surface.into();
        GProfileCard {
            id: id.into(),
            width,
            scale,
            ground,
            dark: false,
            ink: None,
            max_height: f32::MAX,
            offset: (px(0.), px(0.)),
            opacity: 1.,
            banner: None,
            menu: None,
            picture: None,
            ring: surface,
            surface,
            mark: None,
            over_picture: Vec::new(),
            overlay: Vec::new(),
            edge: None,
            children: Vec::new(),
        }
    }

    pub fn dark(mut self, dark: bool) -> Self {
        self.dark = dark;
        self
    }

    pub fn ink(mut self, ink: impl Into<Hsla>) -> Self {
        self.ink = Some(ink.into());
        self
    }

    pub fn max_height(mut self, max_height: f32) -> Self {
        self.max_height = max_height;
        self
    }

    pub fn placed(mut self, offset: (Pixels, Pixels), opacity: f32) -> Self {
        self.offset = offset;
        self.opacity = opacity;
        self
    }

    pub fn banner(mut self, banner: Option<impl Into<ImageSource>>) -> Self {
        self.banner = banner.map(Into::into);
        self
    }

    pub fn menu(mut self, menu: impl IntoElement) -> Self {
        self.menu = Some(menu.into_any_element());
        self
    }

    pub fn picture(mut self, picture: impl IntoElement, ring: impl Into<Hsla>) -> Self {
        self.picture = Some(picture.into_any_element());
        self.ring = ring.into();
        self
    }

    pub fn mark(mut self, mark: Option<GProfileMark>) -> Self {
        self.mark = mark;
        self
    }

    pub fn over_picture(mut self, side: f32, over: impl IntoElement) -> Self {
        let k = scaled(self.scale);
        self.over_picture.push(
            div()
                .absolute()
                .left(k(-(side - PICTURE) / 2.))
                .top(k(-(side - PICTURE) / 2.))
                .size(k(side))
                .child(over)
                .into_any_element(),
        );
        self
    }

    pub fn overlay(mut self, overlay: impl IntoElement) -> Self {
        self.overlay.push(overlay.into_any_element());
        self
    }

    pub fn edge(mut self, edge: Option<Hsla>) -> Self {
        self.edge = edge;
        self
    }
}

impl ParentElement for GProfileCard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

pub fn menu_face(id: impl Into<ElementId>, scale: f32) -> impl IntoElement {
    let k = scaled(scale);
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .size(k(32.))
        .rounded(k(8.))
        .bg(black(0.45))
        .cursor_pointer()
        .hover_dim()
        .child(icon("dots-three", k(16.), white(1.)))
}

impl RenderOnce for GProfileCard {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = scaled(self.scale);
        let round = k(RADIUS);
        let fill = || div().absolute().inset_0();
        let ground = match self.ground {
            GProfileGround::Themed {
                top, bottom, veil, ..
            } => fill()
                .rounded(round)
                .bg(linear_gradient(
                    180.,
                    linear_color_stop(top, 0.),
                    linear_color_stop(bottom, 0.78),
                ))
                .child(fill().rounded(round).bg(veil)),
            GProfileGround::Plain { surface, tint } => {
                fill()
                    .rounded(round)
                    .bg(surface)
                    .child(fill().rounded(round).bg(linear_gradient(
                        180.,
                        linear_color_stop(alpha(tint, 0.16), 0.),
                        linear_color_stop(alpha(tint, 0.05), 1.),
                    )))
            }
        };
        let melt = |seam: Hsla, from: f32| {
            fill().rounded_t(round).bg(linear_gradient(
                180.,
                linear_color_stop(alpha(seam, 0.), from),
                linear_color_stop(seam, 1.),
            ))
        };
        let banner = div()
            .absolute()
            .top_0()
            .left_0()
            .w_full()
            .h(k(BANNER))
            .rounded_t(round)
            .overflow_hidden();
        let banner = match (self.banner, self.ground) {
            (Some(picture), ground) => banner
                .child(
                    img(picture)
                        .absolute()
                        .size_full()
                        .rounded_t(round)
                        .object_fit(ObjectFit::Cover),
                )
                .children(match ground {
                    GProfileGround::Themed { seam, .. } => Some(melt(seam, 0.6)),
                    GProfileGround::Plain { .. } => None,
                }),
            (
                None,
                GProfileGround::Themed {
                    top, light, seam, ..
                },
            ) => banner
                .child(fill().rounded_t(round).bg(linear_gradient(
                    135.,
                    linear_color_stop(light, 0.),
                    linear_color_stop(top, 1.),
                )))
                .child(melt(seam, 0.45)),
            (None, GProfileGround::Plain { tint, .. }) => banner.bg(linear_gradient(
                135.,
                linear_color_stop(tint, 0.),
                linear_color_stop(alpha(tint, 0.7), 1.),
            )),
        };
        let head = div().relative().flex_none().w_full().h(k(BANNER)).children(
            self.menu
                .map(|menu| div().absolute().top(k(10.)).right(k(10.)).child(menu)),
        );
        let surface = self.surface;
        let corner = || div().absolute().right(k(-2.)).bottom(k(-2.)).size(k(24.));
        let mark = self.mark.map(|mark| match mark {
            // The pop makes its element `relative`.
            GProfileMark::Presence(key, color) => corner()
                .child(
                    div()
                        .size_full()
                        .rounded_full()
                        .bg(color)
                        .border(k(4.))
                        .border_color(surface)
                        .g_enter(key, GMotion::pop(), cx),
                )
                .into_any_element(),
            GProfileMark::Icon(name, color) => corner()
                .rounded_full()
                .bg(color)
                .border(k(4.))
                .border_color(surface)
                .flex()
                .items_center()
                .justify_center()
                .child(icon(name, k(11.), white(1.)))
                .into_any_element(),
        });
        let picture = div()
            .absolute()
            .left(k(PICTURE_LEFT))
            .top(k(PICTURE_TOP))
            .size(k(PICTURE))
            .child(
                div()
                    .size_full()
                    .rounded_full()
                    .overflow_hidden()
                    .children(self.picture),
            )
            .child(fill().rounded_full().border(k(5.)).border_color(self.ring))
            .children(self.over_picture)
            .children(mark);
        div()
            .id(self.id.clone())
            .absolute()
            .left(self.offset.0)
            .top(self.offset.1)
            .w(k(self.width))
            .max_h(k(self.max_height))
            .flex()
            .flex_col()
            .rounded(round)
            .shadow(vec![
                BoxShadow::new(px(0.), k(10.), black(if self.dark { 0.5 } else { 0.22 }))
                    .blur_radius(k(28.)),
            ])
            .overflow_hidden()
            .g_text_at(self.scale, text::BODY)
            .when_some(self.ink, |card, ink| card.text_color(ink))
            .opacity(self.opacity)
            .child(ground)
            .child(banner)
            .child(head)
            .child(div().flex_none().h(k(50.)))
            .child(
                div()
                    .id(SharedString::from(format!("{}-body", self.id)))
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .restrict_scroll_to_axis()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(k(14.))
                            .px(k(16.))
                            .pt(k(8.))
                            .pb(k(16.))
                            .children(self.children),
                    ),
            )
            .child(picture)
            .children(self.overlay.into_iter().map(|over| fill().child(over)))
            .children(
                self.edge
                    .map(|edge| fill().rounded(round).border(k(1.5)).border_color(edge)),
            )
    }
}
