use gpui::{
    App, IntoElement, ParentElement, RenderOnce, Role, SharedString, Styled, Window, div,
    prelude::*, px,
};

use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::text;

#[derive(IntoElement)]
pub struct GPageTitle {
    title: SharedString,
    summary: SharedString,
}

impl GPageTitle {
    pub fn new(title: impl Into<SharedString>, summary: impl Into<SharedString>) -> Self {
        GPageTitle {
            title: title.into(),
            summary: summary.into(),
        }
    }
}

impl RenderOnce for GPageTitle {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .w_full()
            .child(
                div()
                    .id(SharedString::from(format!("g-page-title-{}", self.title)))
                    .role(Role::Heading)
                    .aria_level(1)
                    .aria_label(self.title.clone())
                    .g_text(text::LARGE_TITLE)
                    .text_color(colors.text_primary)
                    .child(gpui::Text::new_inaccessible(self.title)),
            )
            .when(!self.summary.is_empty(), |this| {
                this.child(
                    div()
                        .g_text(text::BODY)
                        .text_color(colors.text_discret)
                        .child(self.summary),
                )
            })
    }
}
