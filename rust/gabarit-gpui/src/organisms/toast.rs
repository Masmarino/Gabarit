use std::time::Duration;

use gpui::{
    App, Context, IntoElement, ParentElement, Render, RenderOnce, Role, SharedString, Styled, Task,
    Window, div, prelude::*, px,
};

use crate::assets::icon;
use crate::motion::{self, GMotion, GMotionExt};
use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::{radius, spacing, text};

#[derive(IntoElement)]
pub struct GToastView {
    text: SharedString,
    icon: &'static str,
    action: Option<crate::button::GButton>,
}

impl GToastView {
    pub fn new(text: impl Into<SharedString>, icon: &'static str) -> Self {
        GToastView {
            text: text.into(),
            icon,
            action: None,
        }
    }

    pub fn action(mut self, button: crate::button::GButton) -> Self {
        self.action = Some(button);
        self
    }
}

impl RenderOnce for GToastView {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        crate::glass::glass_on(
            div(),
            crate::glass::GMaterial::liquid(),
            px(radius::PILL),
            cx,
        )
        .id("g-toast")
        .relative()
        .role(Role::Status)
        .aria_label(self.text.clone())
        .flex()
        .flex_none()
        .items_center()
        .gap(px(8.))
        .pl(px(spacing::LG))
        .map(|toast| {
            if self.action.is_some() {
                toast.pr(px(6.)).py(px(5.))
            } else {
                toast.pr(px(spacing::LG)).py(px(spacing::SM))
            }
        })
        .text_color(colors.ink)
        .g_text(text::SUBHEADLINE)
        .font_weight(gpui::FontWeight::MEDIUM)
        .child(icon(self.icon, px(13.), colors.ink).relative())
        .child(
            div()
                .relative()
                .child(gpui::Text::new_inaccessible(self.text)),
        )
        .children(self.action.map(|button| div().relative().child(button)))
    }
}

pub struct GToastCenter {
    current: Option<(SharedString, &'static str)>,
    leaving: bool,
    dismissal: Option<Task<()>>,
}

impl GToastCenter {
    pub fn new() -> Self {
        GToastCenter {
            current: None,
            leaving: false,
            dismissal: None,
        }
    }

    pub fn show(
        &mut self,
        text: impl Into<SharedString>,
        icon: &'static str,
        cx: &mut Context<Self>,
    ) {
        self.current = Some((text.into(), icon));
        self.leaving = false;
        self.dismissal = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(2500))
                .await;
            this.update(cx, |this, cx| {
                this.leaving = true;
                cx.notify();
            })
            .ok();
            cx.background_executor().timer(motion::EXIT).await;
            this.update(cx, |this, cx| {
                this.current = None;
                this.leaving = false;
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    pub fn dismiss(&mut self, cx: &mut Context<Self>) {
        self.current = None;
        self.dismissal = None;
        cx.notify();
    }
}

impl Default for GToastCenter {
    fn default() -> Self {
        Self::new()
    }
}

impl Render for GToastCenter {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let leaving = self.leaving;
        div()
            .absolute()
            .bottom(px(spacing::XXL))
            .left_0()
            .right_0()
            .flex()
            .justify_center()
            .children(self.current.clone().map(|(text, icon)| {
                let toast = div()
                    .id(SharedString::from(format!("toast-{text}")))
                    .child(GToastView::new(text, icon));
                if leaving {
                    toast
                        .g_exit("g-toast-out", GMotion::rise(16.), cx)
                        .into_any_element()
                } else {
                    toast
                        .g_enter(
                            "g-toast-in",
                            GMotion::rise(24.).on_spring(motion::SPRING),
                            cx,
                        )
                        .into_any_element()
                }
            }))
    }
}
