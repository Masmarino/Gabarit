use super::EVENT;
use super::event::GCalendarEvent;
use crate::button::ClickHandler;
use crate::hover::GHover;
use crate::theme::{ActiveTheme, GTextExt, alpha, white};
use crate::tokens::text;
use gpui::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, IntoElement, ParentElement, RenderOnce,
    SharedString, Styled, Window, div, prelude::*, px,
};
use std::rc::Rc;

pub struct GMonthDay {
    id: ElementId,
    number: SharedString,
    today: bool,
    inside: bool,
    events: Vec<GCalendarEvent>,
    more: Option<SharedString>,
    click: ClickHandler,
}

impl GMonthDay {
    pub fn new(
        id: impl Into<ElementId>,
        number: impl Into<SharedString>,
        today: bool,
        inside: bool,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        GMonthDay {
            id: id.into(),
            number: number.into(),
            today,
            inside,
            events: Vec::new(),
            more: None,
            click: Rc::new(click),
        }
    }

    pub fn event(mut self, event: GCalendarEvent) -> Self {
        self.events.push(event);
        self
    }

    pub fn more(mut self, more: Option<impl Into<SharedString>>) -> Self {
        self.more = more.map(Into::into);
        self
    }
}

#[derive(IntoElement)]
pub struct GWeekdays {
    names: Vec<SharedString>,
}

impl GWeekdays {
    pub fn new(names: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        GWeekdays {
            names: names.into_iter().map(Into::into).collect(),
        }
    }
}

impl RenderOnce for GWeekdays {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ink = cx.theme().colors.text_discret;
        div()
            .flex()
            .flex_none()
            .pt(px(8.))
            .pb(px(6.))
            .children(self.names.into_iter().map(|name| {
                div()
                    .flex_1()
                    .flex()
                    .justify_center()
                    .g_text(text::CAPTION_2)
                    .text_color(ink)
                    .child(name)
            }))
    }
}

#[derive(IntoElement)]
pub struct GMonthGrid {
    names: Vec<SharedString>,
    days: Vec<GMonthDay>,
}

impl GMonthGrid {
    pub fn new(names: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        GMonthGrid {
            names: names.into_iter().map(Into::into).collect(),
            days: Vec::new(),
        }
    }

    pub fn weeks() -> Self {
        GMonthGrid {
            names: Vec::new(),
            days: Vec::new(),
        }
    }

    pub fn day(mut self, day: GMonthDay) -> Self {
        self.days.push(day);
        self
    }
}

impl RenderOnce for GMonthGrid {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let edge = alpha(colors.text_primary, 0.08);
        let mut cells: Vec<AnyElement> = self
            .days
            .into_iter()
            .map(|day| {
                let click = day.click;
                div()
                    .id(day.id)
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .px(px(3.))
                    .pt(px(4.))
                    .overflow_hidden()
                    .border_t_1()
                    .border_l_1()
                    .border_color(edge)
                    .cursor_pointer()
                    .hover_veil_of(alpha(colors.text_primary, 0.025))
                    .on_click(move |event, window, cx| click(event, window, cx))
                    .child(
                        div().flex().justify_end().child(
                            div()
                                .min_w(px(24.))
                                .h(px(24.))
                                .px(px(4.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded_full()
                                .g_text(text::CALLOUT)
                                .map(|number| {
                                    if day.today {
                                        number
                                            .bg(colors.accent)
                                            .text_color(white(1.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                    } else if day.inside {
                                        number.text_color(colors.text_primary)
                                    } else {
                                        number.text_color(colors.text_discret)
                                    }
                                })
                                .child(day.number),
                        ),
                    )
                    .children(
                        day.events
                            .into_iter()
                            .map(|event| div().h(px(EVENT)).child(event)),
                    )
                    .children(day.more.map(|more| {
                        div()
                            .px(px(6.))
                            .g_text(text::CAPTION_2)
                            .text_color(colors.text_secondary)
                            .child(more)
                    }))
                    .into_any_element()
            })
            .collect();
        let mut weeks = Vec::new();
        while !cells.is_empty() {
            let rest = cells.split_off(cells.len().min(7));
            weeks.push(div().flex().flex_1().min_h(px(84.)).children(cells));
            cells = rest;
        }
        div()
            .flex()
            .flex_col()
            .size_full()
            .when(!self.names.is_empty(), |month| {
                month.child(GWeekdays::new(self.names))
            })
            .children(weeks)
    }
}
