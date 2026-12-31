use gpui::{
    App, FontWeight, InteractiveElement, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, Styled, Window, div, prelude::*, px,
};

use super::GWeatherSymbol;
use crate::assets::icon;
use crate::theme::{ActiveTheme, GTextExt, alpha};
use crate::tokens::{radius, text};

/// The weather at the top of its page: the temperature, a sentence, a few labels, and the sky drawn large.
#[derive(IntoElement)]
pub struct GWeatherHeader {
    value: SharedString,
    symbol: SharedString,
    lines: Vec<SharedString>,
    labels: Vec<(SharedString, SharedString)>,
}

impl GWeatherHeader {
    pub fn new(
        value: impl Into<SharedString>,
        symbol: impl Into<SharedString>,
        lines: Vec<SharedString>,
    ) -> Self {
        GWeatherHeader {
            value: value.into(),
            symbol: symbol.into(),
            lines,
            labels: Vec::new(),
        }
    }

    /// An icon and a few words each.
    pub fn labels(mut self, labels: Vec<(SharedString, SharedString)>) -> Self {
        self.labels = labels;
        self
    }
}

impl RenderOnce for GWeatherHeader {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let ink = theme.colors.text_primary;
        let ground = if theme.is_dark() {
            alpha(gpui::white(), 0.09)
        } else {
            alpha(gpui::white(), 0.62)
        };
        let sentence = self.lines.join(" ");
        div()
            .relative()
            .w_full()
            .text_color(ink)
            .child(
                div()
                    .absolute()
                    .top(px(-14.))
                    .right(px(0.))
                    .child(GWeatherSymbol::new(self.symbol, 156.)),
            )
            .child(
                div()
                    .g_text(text::DISPLAY)
                    .text_size(px(68.))
                    .line_height(px(76.))
                    .child(self.value),
            )
            .child(
                div()
                    .id("g-weather-sentence")
                    .role(Role::Heading)
                    .aria_level(2)
                    .aria_label(sentence)
                    .pr(px(150.))
                    .g_text(text::TITLE)
                    .text_size(px(21.))
                    .line_height(px(26.))
                    .children(
                        self.lines
                            .into_iter()
                            .map(|line| div().child(gpui::Text::new_inaccessible(line))),
                    ),
            )
            .when(!self.labels.is_empty(), |d| {
                d.child(div().pt(px(12.)).flex().flex_wrap().gap(px(6.)).children(
                    self.labels.into_iter().map(|(name, label)| {
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .px(px(10.))
                            .py(px(5.))
                            .rounded(px(radius::ROW))
                            .bg(ground)
                            .g_text(text::BODY)
                            .text_size(px(12.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(icon(&name, px(14.), ink))
                            .child(label)
                    }),
                ))
            })
    }
}
