use gpui::{
    AnyElement, App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, div, prelude::*, px,
};

use crate::theme::{ActiveTheme, GTextExt, alpha};
use crate::tokens::text;

#[derive(IntoElement)]
pub struct GTranscriptEntry {
    who: SharedString,
    mine: bool,
    children: Vec<AnyElement>,
}

impl GTranscriptEntry {
    pub fn new(who: impl Into<SharedString>, mine: bool) -> Self {
        GTranscriptEntry {
            who: who.into(),
            mine,
            children: Vec::new(),
        }
    }
}

impl ParentElement for GTranscriptEntry {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for GTranscriptEntry {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        div()
            .flex()
            .when(self.mine, |line| line.justify_end())
            .child(
                div()
                    .max_w(px(620.))
                    .px(px(14.))
                    .py(px(10.))
                    .rounded(px(14.))
                    .bg(if self.mine {
                        alpha(colors.accent, 0.16)
                    } else {
                        colors.surface
                    })
                    .border_1()
                    .border_color(colors.hairline)
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(
                        div()
                            .g_text(text::CAPTION)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(colors.text_secondary)
                            .child(self.who),
                    )
                    .children(self.children),
            )
    }
}
