use super::ink::GProfileInk;
use crate::assets::icon;
use crate::button::ClickHandler;
use crate::hover::{GHover, GHoverBox};
use crate::keyboard::GReachable;
use crate::text_field::{GFieldFrame, GTextInput};
use crate::theme::alpha;
use crate::tokens::text;
use crate::zoom::{GScaledText, scaled};
use gpui::{
    App, ClickEvent, Entity, IntoElement, ParentElement, RenderOnce, Role, SharedString, Styled,
    Window, div, prelude::*,
};
use std::rc::Rc;

#[derive(IntoElement)]
pub struct GProfileReply {
    id: SharedString,
    input: Entity<GTextInput>,
    ink: GProfileInk,
    still: Option<SharedString>,
    send: Option<(SharedString, ClickHandler)>,
}

impl GProfileReply {
    pub fn new(id: impl Into<SharedString>, input: Entity<GTextInput>, ink: GProfileInk) -> Self {
        GProfileReply {
            id: id.into(),
            input,
            ink,
            still: None,
            send: None,
        }
    }

    pub fn still(mut self, placeholder: Option<impl Into<SharedString>>) -> Self {
        self.still = placeholder.map(Into::into);
        self
    }

    pub fn on_send(
        mut self,
        label: impl Into<SharedString>,
        send: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.send = Some((label.into(), Rc::new(send)));
        self
    }
}

impl RenderOnce for GProfileReply {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scale = self.ink.scale;
        let k = scaled(scale);
        let colors = self.ink.colors;
        let written = self.input.read(cx).text().to_owned();
        let filled = !written.trim().is_empty();
        self.input.update(cx, |input, _| {
            input.set_placeholder_ink(colors.text_discret)
        });
        let field = match self.still {
            None => GFieldFrame::new(self.input.clone())
                .bare()
                .into_any_element(),
            Some(placeholder) => {
                let (words, ink) = if written.is_empty() {
                    (placeholder, colors.text_discret)
                } else {
                    (written.into(), colors.text_primary)
                };
                div()
                    .w_full()
                    .min_h(k(crate::button::metrics::BUTTON - 16.))
                    .g_text_at(scale, text::BODY)
                    .text_color(ink)
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .text_ellipsis()
                    .child(words)
                    .into_any_element()
            }
        };
        div()
            .flex()
            .items_center()
            .gap(k(8.))
            .px(k(12.))
            .py(k(10.))
            .rounded(k(12.))
            .bg(colors.track)
            .text_color(colors.text_primary)
            .border_1()
            .border_color(alpha(colors.text_discret, 0.))
            .bordered_field(&self.input, colors.text_discret, cx)
            .child(div().flex_1().min_w_0().child(field))
            .children(self.send.filter(|_| filled).map(|(label, send)| {
                div()
                    .id(SharedString::from(format!("{}-send", self.id)))
                    .role(Role::Button)
                    .aria_label(label)
                    .reachable(cx)
                    .cursor_pointer()
                    .hover_dim()
                    .on_click(move |event, window, cx| send(event, window, cx))
                    .child(icon("arrow-circle-up-fill", k(20.), colors.accent))
            }))
    }
}
