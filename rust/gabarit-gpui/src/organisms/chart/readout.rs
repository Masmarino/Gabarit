use super::plot::Readout;
use super::series::GChartSeries;
use crate::theme::{ActiveTheme, GTextExt, alpha};
use crate::tokens::{radius, text};
use gpui::{App, FontWeight, Hsla, IntoElement, ParentElement, Styled, div, px, relative};

pub(super) fn bubble(
    series: &[GChartSeries],
    colors: &[Hsla],
    x: f32,
    index: usize,
    readout: &Readout,
    cx: &App,
) -> impl IntoElement {
    let theme = &cx.theme().colors;
    let mut bubble = div()
        .absolute()
        .top(px(6.))
        .px(px(10.))
        .py(px(7.))
        .flex()
        .flex_col()
        .gap(px(3.))
        .rounded(px(radius::MD))
        .bg(alpha(theme.background, 0.96))
        .border_1()
        .border_color(theme.border)
        .whitespace_nowrap()
        .child(
            div()
                .g_text(text::CAPTION_2)
                .text_color(theme.text_secondary)
                .child((readout.when)(x)),
        );
    bubble = if x < 0.5 {
        bubble.left(relative(x)).ml(px(10.))
    } else {
        bubble.right(relative(1. - x)).mr(px(10.))
    };
    for (s, color) in series.iter().zip(colors) {
        let value = s.values.get(index).copied().filter(|v| v.is_finite());
        let value = value.map_or_else(|| "—".to_owned(), |v| (readout.value)(v));
        bubble = bubble.child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .g_text(text::CAPTION)
                .child(div().size(px(7.)).rounded_full().bg(*color))
                .child(div().text_color(theme.text_secondary).child(s.name.clone()))
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.text_primary)
                        .child(value),
                ),
        );
    }
    bubble
}
