use gpui::{
    App, Hsla, IntoElement, ParentElement, RenderOnce, Role, SharedString, Styled, Window, div,
    prelude::*, px,
};

use crate::assets::icon;
use crate::button::GButton;
use crate::relief::card;
use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::{radius, spacing, text};

#[derive(IntoElement)]
pub struct GEmptyState {
    icon: &'static str,
    title: SharedString,
    message: SharedString,
    action: Option<GButton>,
    plain: Option<Hsla>,
}

impl GEmptyState {
    pub fn new(
        icon: &'static str,
        title: impl Into<SharedString>,
        message: impl Into<SharedString>,
    ) -> Self {
        GEmptyState {
            icon,
            title: title.into(),
            message: message.into(),
            action: None,
            plain: None,
        }
    }

    pub fn plain(mut self, color: impl Into<Hsla>) -> Self {
        self.plain = Some(color.into());
        self
    }

    pub fn action(mut self, button: GButton) -> Self {
        self.action = Some(button);
        self
    }
}

impl RenderOnce for GEmptyState {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(spacing::XL))
            .size_full()
            .child(match self.plain {
                Some(color) => icon(self.icon, px(40.), color).into_any_element(),
                None => card(px(radius::ROW), cx)
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(80.))
                    .child(icon(self.icon, px(32.), colors.text_secondary))
                    .into_any_element(),
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(spacing::XS))
                    .when(!self.title.is_empty(), |words| {
                        words.child(
                            div()
                                .id("g-empty-title")
                                .role(Role::Heading)
                                .aria_label(self.title.clone())
                                .g_text(text::TITLE_3)
                                .text_color(colors.text_primary)
                                .child(gpui::Text::new_inaccessible(self.title)),
                        )
                    })
                    .child(
                        div()
                            .max_w(px(if self.plain.is_some() { 440. } else { 320. }))
                            .text_center()
                            .g_text(text::SUBHEADLINE)
                            .text_color(colors.text_secondary)
                            .child(self.message),
                    ),
            )
            .children(self.action)
    }
}
