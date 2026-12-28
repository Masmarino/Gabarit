use gpui::{
    App, Hsla, IntoElement, ParentElement, RenderOnce, Role, SharedString, Styled, Window, div,
    prelude::*, px,
};

use crate::assets::icon;
use crate::motion::{GMotion, GMotionExt};
use crate::theme::{ActiveTheme, GTextExt, alpha};
use crate::tokens::{radius, spacing, text};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GTone {
    Success,
    Warning,
    Error,
    Info,
}

impl GTone {
    pub fn base(self, cx: &App) -> Hsla {
        let colors = &cx.theme().colors;
        match self {
            GTone::Success => colors.success,
            GTone::Warning => colors.warning,
            GTone::Error => colors.error,
            GTone::Info => colors.info,
        }
    }

    pub fn tint(self, cx: &App) -> Hsla {
        alpha(self.base(cx), 0.14)
    }

    pub fn text(self, cx: &App) -> Hsla {
        let colors = &cx.theme().colors;
        match self {
            GTone::Success => colors.success_text,
            GTone::Warning => colors.warning_text,
            GTone::Error => colors.error_text,
            GTone::Info => colors.info_text,
        }
    }

    pub fn tint_text(self, cx: &App) -> Hsla {
        let colors = &cx.theme().colors;
        match self {
            GTone::Success => colors.success_on_tint,
            GTone::Warning => colors.warning_on_tint,
            GTone::Error => colors.error_on_tint,
            GTone::Info => colors.info_on_tint,
        }
    }

    pub(crate) fn symbol(self) -> &'static str {
        match self {
            GTone::Success => "check-circle",
            GTone::Warning => "warning",
            GTone::Error => "warning-circle",
            GTone::Info => "info",
        }
    }
}

#[derive(IntoElement)]
pub struct GBadge {
    title: SharedString,
    icon: Option<&'static str>,
    tone: Option<GTone>,
}

impl GBadge {
    pub fn new(title: impl Into<SharedString>) -> Self {
        GBadge {
            title: title.into(),
            icon: None,
            tone: None,
        }
    }

    pub fn icon(mut self, name: &'static str) -> Self {
        self.icon = Some(name);
        self
    }

    pub fn tone(mut self, tone: GTone) -> Self {
        self.tone = Some(tone);
        self
    }
}

impl RenderOnce for GBadge {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let foreground = self.tone.map_or_else(
            || crate::glass::thin_glass_ink(cx),
            |tone| crate::glass::legible_on_glass(tone.tint_text(cx), 0.5, Some(tone.tint(cx)), cx),
        );
        let shape = px(radius::PILL);
        crate::glass::glass_on(div(), crate::glass::GMaterial::liquid_thin(), shape, cx)
            .relative()
            .when_some(self.tone, |this, tone| {
                this.child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .rounded(shape)
                        .bg(tone.tint(cx)),
                )
            })
            .flex()
            .flex_none()
            .items_center()
            .gap(px(4.))
            .px(px(spacing::XS))
            .py(px(spacing::XXS / 2.0))
            .text_color(foreground)
            .g_text(text::CAPTION_2)
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .whitespace_nowrap()
            .when_some(self.icon, |this, name| {
                this.child(icon(name, px(11.), foreground).relative())
            })
            .child(div().relative().child(self.title))
    }
}

pub(crate) fn badge_text(count: usize) -> String {
    if count > 99 {
        "99+".into()
    } else {
        count.to_string()
    }
}

#[derive(IntoElement)]
pub struct GUnreadBadge {
    count: usize,
    colors: Option<(Hsla, Hsla)>,
}

impl GUnreadBadge {
    pub fn new(count: usize) -> Self {
        GUnreadBadge {
            count,
            colors: None,
        }
    }

    pub fn color(mut self, ground: impl Into<Hsla>, ink: impl Into<Hsla>) -> Self {
        self.colors = Some((ground.into(), ink.into()));
        self
    }
}

impl RenderOnce for GUnreadBadge {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let (ground, ink) = self.colors.unwrap_or_else(|| {
            (
                colors.accent,
                cx.theme().on_accent().unwrap_or(gpui::white()),
            )
        });
        let label = badge_text(self.count);
        let count = self.count as u64;
        div()
            .id(SharedString::from(format!("unread-{}", self.count)))
            .role(Role::Status)
            .aria_label(SharedString::from(format!("{label} unread")))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .min_w(px(18.))
            .h(px(18.))
            .px(px(5.))
            .rounded_full()
            .bg(ground)
            .text_color(ink)
            .g_text(text::CAPTION_2)
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .child(gpui::Text::new_inaccessible(label.into()))
            .g_enter_on_change("g-unread", count, GMotion::pop(), window, cx)
    }
}

pub fn tag(label: impl Into<SharedString>, ground: Hsla, ink: Hsla) -> gpui::Div {
    div()
        .flex_none()
        .px(px(6.))
        .py(px(1.))
        .rounded(px(4.))
        .bg(ground)
        .text_color(ink)
        .g_text(text::CAPTION_2)
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .child(label.into())
}
