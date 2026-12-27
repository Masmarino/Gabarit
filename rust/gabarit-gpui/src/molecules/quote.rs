use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, FontWeight, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, Styled, Window, div, prelude::*, px,
};

use crate::button::ClickHandler;
use crate::chat_bubble::GBubbleInk;
use crate::hover::GHover;
use crate::keyboard::GReachable;
use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::{radius, text};

#[derive(IntoElement)]
pub struct GQuote {
    id: SharedString,
    label: SharedString,
    author: SharedString,
    ink: GBubbleInk,
    body: Option<AnyElement>,
    click: Option<ClickHandler>,
}

impl GQuote {
    pub fn new(
        id: impl Into<SharedString>,
        author: impl Into<SharedString>,
        ink: GBubbleInk,
    ) -> Self {
        let author = author.into();
        GQuote {
            id: id.into(),
            label: author.clone(),
            author,
            ink,
            body: None,
            click: None,
        }
    }

    pub fn text(mut self, quoted: impl Into<SharedString>) -> Self {
        let quoted: SharedString = quoted.into();
        self.body = Some(
            div()
                .line_clamp(2)
                .text_ellipsis()
                .child(quoted)
                .into_any_element(),
        );
        self
    }

    pub fn body(mut self, body: impl IntoElement) -> Self {
        self.body = Some(body.into_any_element());
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn on_click(
        mut self,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.click = Some(Rc::new(click));
        self
    }
}

impl RenderOnce for GQuote {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ink = self.ink;
        div()
            .id(self.id)
            .when_some(self.click, |quote, click| {
                quote
                    .role(Role::Button)
                    .aria_label(self.label)
                    .reachable(cx)
                    .cursor_pointer()
                    .hover_dim()
                    .on_click(move |event, window, cx| {
                        cx.stop_propagation();
                        click(event, window, cx);
                    })
            })
            // Not a flex row: GPUI would measure the quoted text on one line, and it would overflow.
            .relative()
            .mb(px(6.))
            .py(px(6.))
            .pr(px(6.))
            .pl(px(6. + 3. + 8.))
            .rounded(px(radius::MD))
            .bg(ink.hollow)
            .child(
                div()
                    .absolute()
                    .left(px(6.))
                    .top(px(6.))
                    .bottom(px(6.))
                    .w(px(3.))
                    .rounded_full()
                    .bg(ink.mark),
            )
            .child(
                div()
                    .g_text(text::CAPTION)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(ink.name)
                    .child(self.author),
            )
            .children(self.body.map(|body| {
                div()
                    .g_text(text::CALLOUT)
                    .text_color(ink.quoted)
                    .child(body)
            }))
    }
}

pub fn quoted(cx: &App) -> gpui::Div {
    div()
        .pl(px(12.))
        .border_l_2()
        .border_color(cx.theme().colors.hairline)
        .overflow_hidden()
}
