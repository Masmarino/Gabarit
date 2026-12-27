use gpui::{
    AnyElement, App, Hsla, IntoElement, ParentElement, RenderOnce, Role, SharedString, Styled,
    Window, div, prelude::*, px,
};

use crate::assets::icon;
use crate::atoms::badge::GTone;
use crate::theme::{ActiveTheme, GTextExt, alpha};
use crate::tokens::{GTextStyle, text};

#[derive(IntoElement)]
pub struct GNotice {
    text: SharedString,
    icon: Option<SharedString>,
    icon_color: Option<Hsla>,
    tone: Option<GTone>,
    bare: bool,
    small: bool,
    lines: Option<usize>,
    children: Vec<AnyElement>,
}

impl GNotice {
    pub fn new(text: impl Into<SharedString>) -> Self {
        GNotice {
            text: text.into(),
            icon: None,
            icon_color: None,
            tone: None,
            bare: false,
            small: false,
            lines: None,
            children: Vec::new(),
        }
    }

    pub fn tone(mut self, tone: GTone) -> Self {
        self.tone = Some(tone);
        self
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn icon_color(mut self, color: impl Into<Hsla>) -> Self {
        self.icon_color = Some(color.into());
        self
    }

    pub fn bare(mut self) -> Self {
        self.bare = true;
        self
    }

    pub fn small(mut self) -> Self {
        self.small = true;
        self
    }

    pub fn lines(mut self, lines: usize) -> Self {
        self.lines = Some(lines);
        self
    }
}

impl ParentElement for GNotice {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for GNotice {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let (style, size, x, y): (GTextStyle, f32, f32, f32) = if self.small {
            (text::CAPTION, 12., 8., 6.)
        } else {
            (text::CALLOUT, 15., 12., 8.)
        };
        let ink = match self.tone {
            Some(tone) if self.bare || self.small => tone.text(cx),
            _ => colors.text_primary,
        };
        let icon_color = self
            .icon_color
            .or(self.tone.map(|tone| tone.text(cx)))
            .unwrap_or(colors.text_secondary);
        let alone = self.children.is_empty();
        div()
            .id(SharedString::from(format!("notice-{}", self.text)))
            .role(Role::Status)
            .aria_label(self.text.clone())
            .flex()
            .map(|notice| {
                if alone {
                    notice.items_start()
                } else {
                    notice.flex_wrap().items_center()
                }
            })
            .gap(px(8.))
            .when(!self.bare, |notice| {
                notice
                    .px(px(x))
                    .py(px(y))
                    .rounded(px(10.))
                    .bg(match self.tone {
                        Some(tone) if !self.small => alpha(tone.base(cx), 0.12),
                        _ => colors.glass_hollow,
                    })
            })
            .children(
                self.icon
                    .map(|name| div().pt(px(1.)).child(icon(&name, px(size), icon_color))),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .g_text(style)
                    .text_color(ink)
                    .when_some(self.lines, |text, lines| text.line_clamp(lines))
                    .child(gpui::Text::new_inaccessible(self.text)),
            )
            .children(self.children)
    }
}
