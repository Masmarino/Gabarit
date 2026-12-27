use std::time::Duration;

use gpui::{
    Animation, AnimationExt, App, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, div, linear_color_stop, linear_gradient, prelude::*, px, relative,
};

use crate::theme::{ActiveTheme, alpha};
use crate::tokens::radius;

#[derive(IntoElement)]
pub struct GSkeleton {
    id: SharedString,
    height: f32,
    radius: f32,
}

impl GSkeleton {
    pub fn new(id: impl Into<SharedString>, height: f32) -> Self {
        GSkeleton {
            id: id.into(),
            height,
            radius: radius::MD,
        }
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }
}

impl RenderOnce for GSkeleton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let still = cx.theme().reduce_motion;
        let shimmer = alpha(colors.surface, 0.6);
        div()
            .relative()
            .overflow_hidden()
            .h(px(self.height))
            .w_full()
            .rounded(px(self.radius))
            .bg(colors.track)
            .when(!still, |this| {
                let half = |rising: bool| {
                    let (from, to) = if rising {
                        (alpha(shimmer, 0.0), shimmer)
                    } else {
                        (shimmer, alpha(shimmer, 0.0))
                    };
                    div().h_full().w(relative(0.5)).bg(linear_gradient(
                        90.0,
                        linear_color_stop(from, 0.0),
                        linear_color_stop(to, 1.0),
                    ))
                };
                this.child(
                    div()
                        .absolute()
                        .top_0()
                        .h_full()
                        .w(relative(0.6))
                        .flex()
                        .child(half(true))
                        .child(half(false))
                        .with_animation(
                            SharedString::from(format!("{}-shimmer", self.id)),
                            Animation::new(Duration::from_millis(1400)).repeat(),
                            |this, delta| this.left(relative(1.4 * delta - 0.6)),
                        ),
                )
            })
    }
}
