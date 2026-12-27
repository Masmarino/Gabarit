use std::rc::Rc;

use gpui::{
    App, ClickEvent, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, div, px,
};

use crate::assets::icon;
use crate::atoms::text_link::GTextLink;
use crate::button::ClickHandler;
use crate::theme::{ActiveTheme, GTextExt, alpha};
use crate::tokens::text;

#[derive(IntoElement)]
pub struct GThreadLine {
    icon: &'static str,
    title: SharedString,
    detail: SharedString,
    failed: bool,
    action: Option<(SharedString, SharedString, ClickHandler)>,
}

impl GThreadLine {
    pub fn new(
        icon: &'static str,
        title: impl Into<SharedString>,
        detail: impl Into<SharedString>,
    ) -> Self {
        GThreadLine {
            icon,
            title: title.into(),
            detail: detail.into(),
            failed: false,
            action: None,
        }
    }

    pub fn failed(mut self, failed: bool) -> Self {
        self.failed = failed;
        self
    }

    pub fn action(
        mut self,
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some((id.into(), label.into(), Rc::new(click)));
        self
    }
}

impl RenderOnce for GThreadLine {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let (mark, ink) = if self.failed {
            (colors.error_text, colors.error_text)
        } else {
            (colors.text_secondary, colors.text_primary)
        };
        div()
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(14.))
            .py(px(8.))
            .rounded_full()
            .bg(colors.surface)
            .border_1()
            .border_color(colors.hairline)
            .child(icon(self.icon, px(14.), mark))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .g_text(text::CAPTION)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(ink)
                            .child(self.title),
                    )
                    .child(
                        div()
                            .g_text(text::CAPTION_2)
                            .text_color(colors.text_secondary)
                            .child(self.detail),
                    ),
            )
            .children(self.action.map(|(id, label, click)| {
                div()
                    .ml(px(4.))
                    .child(GTextLink::new(id, label).strong().boxed().on_click(
                        move |event, window, cx| {
                            cx.stop_propagation();
                            click(event, window, cx);
                        },
                    ))
            }))
    }
}

pub fn lit_line<E: Styled>(line: E, lit: bool, cx: &App) -> E {
    if !lit {
        return line;
    }
    let wash = if cx.theme().is_dark() { 0.08 } else { 0.06 };
    line.bg(alpha(cx.theme().colors.accent, wash))
}
