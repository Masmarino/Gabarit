use gpui::{
    App, Hsla, ImageSource, IntoElement, RenderOnce, StyleRefinement, Styled, Window, div, hsla,
    linear_color_stop, linear_gradient, prelude::*, px,
};

use crate::corners::{self, GCorners};
use crate::theme::{ActiveTheme, alpha};

#[derive(IntoElement)]
pub struct GCover {
    radius: f32,
    picture: Option<ImageSource>,
    color: Option<Hsla>,
    shaded: bool,
    top: bool,
    style: StyleRefinement,
}

impl GCover {
    pub fn new(radius: f32) -> Self {
        GCover {
            radius,
            picture: None,
            color: None,
            shaded: false,
            top: false,
            style: StyleRefinement::default(),
        }
    }

    pub fn picture(mut self, picture: Option<impl Into<ImageSource>>) -> Self {
        self.picture = picture.map(Into::into);
        self
    }

    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    pub fn raised(mut self) -> Self {
        self.shaded = true;
        self
    }

    pub fn top_only(mut self) -> Self {
        self.top = true;
        self
    }
}

impl Styled for GCover {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for GCover {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let radius = self.radius;
        let round = if self.top {
            corners::top(radius)
        } else {
            gpui::Corners::all(px(radius))
        };
        let mut cover = div()
            .relative()
            .flex_none()
            .corners(round)
            .bg(self
                .color
                .unwrap_or_else(|| alpha(cx.theme().colors.track, 0.9)))
            .children(self.picture.map(|picture| {
                corners::rounded_image(picture, radius)
                    .corners(round)
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
            }))
            .when(self.shaded, |cover| {
                cover.child(
                    div()
                        .absolute()
                        .inset_0()
                        .corners(round)
                        .bg(linear_gradient(
                            180.,
                            linear_color_stop(hsla(0., 0., 0., 0.), 0.45),
                            linear_color_stop(hsla(0., 0., 0., 0.28), 1.),
                        )),
                )
            });
        cover.style().refine(&self.style);
        cover
    }
}

pub fn plinth(cx: &App) -> gpui::Div {
    div()
        .flex_none()
        .p(px(3.))
        .rounded(px(13.))
        .bg(cx.theme().colors.surface)
}
