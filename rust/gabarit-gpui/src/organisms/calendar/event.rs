use crate::button::ClickHandler;
use crate::hover::GHover;
use crate::keyboard::GReachable;
use crate::theme::{ActiveTheme, GTextExt, alpha};
use crate::tokens::text;
use gpui::{
    App, ClickEvent, ElementId, FontWeight, Hsla, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, Styled, Window, div, prelude::*, px,
};
use std::rc::Rc;

#[derive(IntoElement)]
pub struct GCalendarEvent {
    id: ElementId,
    title: SharedString,
    time: Option<SharedString>,
    color: Hsla,
    click: Option<ClickHandler>,
}

impl GCalendarEvent {
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        color: impl Into<Hsla>,
    ) -> Self {
        GCalendarEvent {
            id: id.into(),
            title: title.into(),
            time: None,
            color: color.into(),
            click: None,
        }
    }

    pub fn time(mut self, time: Option<impl Into<SharedString>>) -> Self {
        self.time = time.map(Into::into);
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

impl RenderOnce for GCalendarEvent {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(self.title.clone())
            .size_full()
            .overflow_hidden()
            .px(px(6.))
            .py(px(2.))
            .rounded(px(6.))
            .bg(alpha(self.color, 0.22))
            .border_l(px(3.))
            .border_color(self.color)
            .when_some(self.click, |event, click| {
                event
                    .reachable(cx)
                    .cursor_pointer()
                    .hover_veil_of(alpha(colors.text_primary, 0.05))
                    .on_click(move |event, window, cx| {
                        cx.stop_propagation();
                        click(event, window, cx);
                    })
            })
            .child(
                div()
                    .g_text(text::CAPTION)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(colors.text_primary)
                    .truncate()
                    .child(self.title),
            )
            .children(self.time.map(|time| {
                div()
                    .g_text(text::CAPTION_2)
                    .text_color(colors.text_secondary)
                    .truncate()
                    .child(time)
            }))
    }
}

#[derive(IntoElement)]
pub struct GAgendaRow {
    id: ElementId,
    time: SharedString,
    title: SharedString,
    place: SharedString,
    color: Hsla,
    click: Option<ClickHandler>,
}

impl GAgendaRow {
    pub fn new(
        id: impl Into<ElementId>,
        time: impl Into<SharedString>,
        title: impl Into<SharedString>,
        color: impl Into<Hsla>,
    ) -> Self {
        GAgendaRow {
            id: id.into(),
            time: time.into(),
            title: title.into(),
            place: SharedString::default(),
            color: color.into(),
            click: None,
        }
    }

    pub fn place(mut self, place: impl Into<SharedString>) -> Self {
        self.place = place.into();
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

impl RenderOnce for GAgendaRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        div()
            .id(self.id)
            .role(Role::ListItem)
            .aria_label(SharedString::from(format!("{}, {}", self.title, self.time)))
            .flex()
            .items_center()
            .gap(px(12.))
            .px(px(8.))
            .py(px(8.))
            .rounded(px(8.))
            .when_some(self.click, |row, click| {
                row.reachable(cx)
                    .cursor_pointer()
                    .hover_veil_of(colors.row_hover)
                    .on_click(move |event, window, cx| click(event, window, cx))
            })
            .child(div().w(px(4.)).h(px(34.)).rounded_full().bg(self.color))
            .child(
                div()
                    .w(px(110.))
                    .flex_none()
                    .g_text(text::CALLOUT)
                    .text_color(colors.text_secondary)
                    .child(self.time),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .g_text(text::BODY)
                            .text_color(colors.text_primary)
                            .truncate()
                            .child(self.title),
                    )
                    .when(!self.place.is_empty(), |column| {
                        column.child(
                            div()
                                .g_text(text::CAPTION)
                                .text_color(colors.text_discret)
                                .truncate()
                                .child(self.place),
                        )
                    }),
            )
    }
}
