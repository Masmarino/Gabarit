use gpui::{
    AnyElement, App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, div, px, white,
};

use crate::assets::icon;
use crate::disc::GDisc;
use crate::glass::{GGlassDensity, GMaterial, panel};
use crate::theme::{ActiveTheme, GTextExt, alpha};
use crate::tokens::text;

#[derive(IntoElement)]
pub struct GContentGate {
    mark: SharedString,
    title: SharedString,
    message: SharedString,
    actions: Vec<AnyElement>,
}

impl GContentGate {
    pub fn new(
        mark: impl Into<SharedString>,
        title: impl Into<SharedString>,
        message: impl Into<SharedString>,
    ) -> Self {
        GContentGate {
            mark: mark.into(),
            title: title.into(),
            message: message.into(),
            actions: Vec::new(),
        }
    }
}

impl ParentElement for GContentGate {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.actions.extend(elements);
    }
}

impl RenderOnce for GContentGate {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .p(px(24.))
            .bg(colors.background)
            .child(
                panel(GMaterial::content(GGlassDensity::Thick), 22., cx)
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(14.))
                    .max_w(px(420.))
                    .px(px(22.))
                    .py(px(28.))
                    .child(
                        GDisc::new(72.)
                            .color(colors.error)
                            .text_size(px(26.))
                            .font_weight(FontWeight::EXTRA_BOLD)
                            .text_color(white())
                            .child(self.mark),
                    )
                    .child(
                        div()
                            .g_text(text::TITLE_3)
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(self.title),
                    )
                    .child(
                        div()
                            .g_text(text::CALLOUT)
                            .text_color(colors.text_secondary)
                            .text_center()
                            .child(self.message),
                    )
                    .children(self.actions),
            )
    }
}

#[derive(IntoElement)]
pub struct GWelcomeCard {
    icon: &'static str,
    title: SharedString,
    message: SharedString,
    actions: Vec<AnyElement>,
}

impl GWelcomeCard {
    pub fn new(
        icon: &'static str,
        title: impl Into<SharedString>,
        message: impl Into<SharedString>,
    ) -> Self {
        GWelcomeCard {
            icon,
            title: title.into(),
            message: message.into(),
            actions: Vec::new(),
        }
    }
}

impl ParentElement for GWelcomeCard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.actions.extend(elements);
    }
}

impl RenderOnce for GWelcomeCard {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        panel(GMaterial::content(GGlassDensity::Thick), 16., cx)
            .flex()
            .items_start()
            .gap(px(12.))
            .px(px(14.))
            .py(px(12.))
            .border_1()
            .border_color(alpha(colors.accent, 0.35))
            .child(icon(self.icon, px(22.), colors.accent_text))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap(px(2.))
                    .child(div().g_text(text::HEADLINE).child(self.title))
                    .child(
                        div()
                            .g_text(text::CALLOUT)
                            .text_color(colors.text_secondary)
                            .child(self.message),
                    ),
            )
            .children(self.actions)
    }
}
