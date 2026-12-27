use gpui::{App, Hsla, IntoElement, ParentElement, RenderOnce, Styled, Window, div, px};

use crate::theme::ActiveTheme;

#[derive(gpui::IntoElement)]
pub struct GEqualizer {
    seconds: f64,
    color: Option<Hsla>,
}

const BARS: [(f64, f64); 3] = [(5.1, 0.), (7.3, 1.7), (4.2, 3.1)];

impl GEqualizer {
    pub fn new(seconds: f64) -> Self {
        GEqualizer {
            seconds,
            color: None,
        }
    }

    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }
}

impl RenderOnce for GEqualizer {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self.color.unwrap_or(cx.theme().colors.accent);
        let seconds = self.seconds;
        div()
            .flex()
            .items_end()
            .justify_center()
            .gap(px(1.5))
            .size(px(11.))
            .flex_none()
            .children(BARS.into_iter().map(move |(pace, start)| {
                let height = 3. + 7. * ((seconds * pace + start).sin() + 1.) / 2.;
                div()
                    .w(px(2.2))
                    .h(px(height as f32))
                    .rounded_full()
                    .bg(color)
            }))
    }
}
