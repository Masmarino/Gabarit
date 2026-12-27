use gpui::{
    App, IntoElement, ParentElement, RenderOnce, Role, SharedString, Styled, Window, div,
    prelude::*, px,
};

use crate::assets::icon;
use crate::atoms::badge::GTone;
use crate::button::GButton;
use crate::theme::{ActiveTheme, GTextExt, alpha};
use crate::tokens::{radius, text};

#[derive(IntoElement)]
pub struct GBanner {
    tone: GTone,
    title: SharedString,
    message: Option<SharedString>,
    action: Option<GButton>,
}

impl GBanner {
    pub fn new(tone: GTone, title: impl Into<SharedString>) -> Self {
        GBanner {
            tone,
            title: title.into(),
            message: None,
            action: None,
        }
    }

    pub fn message(mut self, message: impl Into<SharedString>) -> Self {
        self.message = Some(message.into());
        self
    }

    pub fn action(mut self, button: GButton) -> Self {
        self.action = Some(button);
        self
    }
}

impl RenderOnce for GBanner {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let tone = self.tone;
        div()
            .id(SharedString::from(format!("banner-{}", self.title)))
            .role(Role::Alert)
            .aria_label(self.title.clone())
            .flex()
            .items_center()
            .gap(px(12.))
            .px(px(14.))
            .py(px(10.))
            .rounded(px(radius::GLASS))
            .bg(alpha(tone.base(cx), 0.1))
            .border_1()
            .border_color(alpha(tone.base(cx), 0.35))
            .child(icon(tone.symbol(), px(16.), tone.text(cx)))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .gap(px(2.))
                    .child(
                        div()
                            .g_text(text::HEADLINE)
                            .text_color(colors.text_primary)
                            .child(self.title),
                    )
                    .when_some(self.message, |this, message| {
                        this.child(
                            div()
                                .g_text(text::CALLOUT)
                                .text_color(colors.text_secondary)
                                .child(message),
                        )
                    }),
            )
            .children(self.action)
    }
}
