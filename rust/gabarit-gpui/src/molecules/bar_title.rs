use gpui::{
    App, IntoElement, ParentElement, RenderOnce, Role, SharedString, Styled, Window, div,
    prelude::*,
};

use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::text;

#[derive(IntoElement)]
pub struct GBarTitle {
    title: SharedString,
    subtitle: Option<SharedString>,
    in_sheet: bool,
}

impl GBarTitle {
    pub fn new(title: impl Into<SharedString>) -> Self {
        GBarTitle {
            title: title.into(),
            subtitle: None,
            in_sheet: false,
        }
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn in_sheet(mut self) -> Self {
        self.in_sheet = true;
        self
    }
}

impl RenderOnce for GBarTitle {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let (title, discret) = if self.in_sheet {
            (theme.colors.text_primary, theme.colors.text_discret)
        } else {
            let bar = theme.bars;
            (bar.text, bar.text_discret)
        };
        div()
            .id(SharedString::from(format!("g-bar-title-{}", self.title)))
            .role(Role::Heading)
            .aria_label(self.title.clone())
            .flex()
            .flex_col()
            .flex_none()
            .child(
                div()
                    .g_text(text::TITLE_3)
                    .text_color(title)
                    .child(gpui::Text::new_inaccessible(self.title)),
            )
            .when_some(
                self.subtitle.filter(|subtitle| !subtitle.is_empty()),
                |this, subtitle| {
                    this.child(
                        div()
                            .g_text(text::CAPTION_2)
                            .text_color(discret)
                            .child(subtitle),
                    )
                },
            )
    }
}
