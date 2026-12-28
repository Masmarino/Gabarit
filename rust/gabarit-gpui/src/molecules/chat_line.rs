use gpui::{
    AnyElement, App, BoxShadow, Hsla, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, div, px, white,
};

use crate::molecules::chat_bubble::received_ground;
use crate::theme::ActiveTheme;
use crate::tokens::text;
use crate::zoom::{GScaledText, scaled};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Asked,
    Answered,
    Notice,
}

#[derive(IntoElement)]
pub struct GChatLine {
    text: SharedString,
    side: Side,
    ground: Option<Hsla>,
    avatar: Option<AnyElement>,
    scale: f32,
}

impl GChatLine {
    fn new(text: impl Into<SharedString>, side: Side) -> Self {
        GChatLine {
            text: text.into(),
            side,
            ground: None,
            avatar: None,
            scale: 1.,
        }
    }

    pub fn asked(text: impl Into<SharedString>) -> Self {
        Self::new(text, Side::Asked)
    }

    pub fn answered(text: impl Into<SharedString>) -> Self {
        Self::new(text, Side::Answered)
    }

    pub fn notice(text: impl Into<SharedString>) -> Self {
        Self::new(text, Side::Notice)
    }

    pub fn ground(mut self, ground: impl Into<Hsla>) -> Self {
        self.ground = Some(ground.into());
        self
    }

    pub fn avatar(mut self, avatar: impl IntoElement) -> Self {
        self.avatar = Some(avatar.into_any_element());
        self
    }

    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }
}

impl RenderOnce for GChatLine {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = scaled(self.scale);
        let theme = cx.theme();
        let colors = theme.colors;
        let bubble = div()
            .px(k(12.))
            .py(k(8.))
            .rounded(k(14.))
            .g_text_at(self.scale, text::BODY);
        match self.side {
            Side::Notice => div()
                .flex()
                .justify_center()
                .g_text_at(self.scale, text::CAPTION)
                .text_color(colors.text_secondary)
                .child(self.text),
            Side::Asked => {
                let (ground, ink) = match self.ground {
                    Some(ground) => (ground, white()),
                    None => (colors.accent, theme.on_accent().unwrap_or_else(white)),
                };
                div().flex().justify_end().child(
                    bubble
                        .max_w(k(290.))
                        .rounded_br(k(4.))
                        .bg(ground)
                        .text_color(ink)
                        .child(self.text),
                )
            }
            Side::Answered => div()
                .flex()
                .items_end()
                .gap(k(4.))
                .child(
                    div()
                        .w(k(40.))
                        .flex_none()
                        .flex()
                        .justify_center()
                        .children(self.avatar),
                )
                .child(
                    bubble
                        .max_w(k(280.))
                        .rounded_bl(k(4.))
                        .bg(received_ground(cx))
                        .shadow(vec![
                            BoxShadow::new(px(0.), px(1.), colors.glass_rim_top).inset(),
                        ])
                        .text_color(colors.ink)
                        .child(self.text),
                ),
        }
    }
}
