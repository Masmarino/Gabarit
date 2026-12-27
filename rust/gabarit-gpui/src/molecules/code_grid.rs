use gpui::{
    App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, px,
};

use crate::theme::{ActiveTheme, GTextExt, alpha};
use crate::tokens::{radius, text};

#[derive(IntoElement)]
pub struct GCodeGrid {
    items: Vec<SharedString>,
    numbered: bool,
    font: Option<SharedString>,
}

impl GCodeGrid {
    pub fn words(words: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        GCodeGrid {
            items: words.into_iter().map(Into::into).collect(),
            numbered: true,
            font: None,
        }
    }

    pub fn groups(groups: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        GCodeGrid {
            numbered: false,
            ..Self::words(groups)
        }
    }

    pub fn font(mut self, font: impl Into<SharedString>) -> Self {
        self.font = Some(font.into());
        self
    }
}

impl RenderOnce for GCodeGrid {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let grid = div().flex().flex_wrap().w_full();
        if self.numbered {
            return grid
                .gap(px(6.))
                .children(self.items.into_iter().enumerate().map(|(rank, word)| {
                    div()
                        .w(px(98.))
                        .flex()
                        .items_baseline()
                        .gap(px(6.))
                        .px(px(8.))
                        .py(px(5.))
                        .rounded(px(radius::MD))
                        .bg(alpha(colors.text_primary, 0.05))
                        .child(
                            div()
                                .w(px(16.))
                                .g_text(text::CAPTION)
                                .text_color(colors.text_discret)
                                .child((rank + 1).to_string()),
                        )
                        .child(
                            div()
                                .g_text(text::BODY)
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(colors.text_primary)
                                .child(word),
                        )
                }));
        }
        let font = self
            .font
            .unwrap_or_else(|| crate::theme::family(text::MONO.family).into());
        grid.gap(px(10.))
            .justify_center()
            .children(self.items.into_iter().map(|group| {
                div()
                    .w(px(72.))
                    .py(px(6.))
                    .rounded(px(radius::MD))
                    .bg(colors.surface)
                    .border_1()
                    .border_color(colors.hairline)
                    .flex()
                    .justify_center()
                    .g_text(text::HEADLINE)
                    .font_family(font.clone())
                    .child(group)
            }))
    }
}
