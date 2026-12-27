use super::EVENT;
use super::event::GCalendarEvent;
use crate::button::ClickHandler;
use crate::dot::GDot;
use crate::theme::{ActiveTheme, GTextExt, alpha, white};
use crate::tokens::text;
use gpui::{
    AnyElement, App, ClickEvent, ElementId, IntoElement, ParentElement, RenderOnce, ScrollEvent,
    ScrollHandle, SharedString, Styled, Window, div, prelude::*, px, relative,
};
use std::rc::Rc;

type OnScroll = Rc<dyn Fn(&ScrollEvent, &mut Window, &mut App)>;

pub const HOUR: f32 = 48.;

const HOURS: f32 = 56.;

const HEADS: f32 = 46.;

struct Placed {
    top: f32,
    height: f32,
    left: f32,
    width: f32,
    over: bool,
    event: GCalendarEvent,
}

pub struct GTimeDay {
    id: ElementId,
    name: SharedString,
    number: SharedString,
    today: bool,
    all_day: Vec<GCalendarEvent>,
    events: Vec<Placed>,
    now: Option<f32>,
    click: Option<ClickHandler>,
}

impl GTimeDay {
    pub fn new(
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        number: impl Into<SharedString>,
        today: bool,
    ) -> Self {
        GTimeDay {
            id: id.into(),
            name: name.into(),
            number: number.into(),
            today,
            all_day: Vec::new(),
            events: Vec::new(),
            now: None,
            click: None,
        }
    }

    pub fn all_day(mut self, event: GCalendarEvent) -> Self {
        self.all_day.push(event);
        self
    }

    pub fn event(
        mut self,
        from: f32,
        to: f32,
        (rank, of): (usize, usize),
        event: GCalendarEvent,
    ) -> Self {
        let top = from * HOUR;
        let over = of > 1;
        let width = if over {
            (2. / (of as f32 + 1.)).min(1.)
        } else {
            1.
        };
        self.events.push(Placed {
            top,
            height: (to * HOUR - top).max(EVENT),
            left: if over {
                rank as f32 * (1. - width) / (of as f32 - 1.)
            } else {
                0.
            },
            width,
            over,
            event,
        });
        self
    }

    pub fn now(mut self, hour: Option<f32>) -> Self {
        self.now = hour;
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

#[derive(IntoElement)]
pub struct GTimeGrid {
    id: SharedString,
    scroll: ScrollHandle,
    all_day: SharedString,
    hour: Box<dyn Fn(u32) -> String>,
    days: Vec<GTimeDay>,
    from: f32,
    shown: Option<usize>,
    on_scroll: Option<OnScroll>,
    under: Option<AnyElement>,
}

impl GTimeGrid {
    pub fn new(
        id: impl Into<SharedString>,
        scroll: &ScrollHandle,
        all_day: impl Into<SharedString>,
        hour: impl Fn(u32) -> String + 'static,
    ) -> Self {
        GTimeGrid {
            id: id.into(),
            scroll: scroll.clone(),
            all_day: all_day.into(),
            hour: Box::new(hour),
            days: Vec::new(),
            from: 0.,
            shown: None,
            on_scroll: None,
            under: None,
        }
    }

    pub fn slide(mut self, from: f32, shown: usize) -> Self {
        self.from = from;
        self.shown = Some(shown);
        self
    }

    pub fn on_scroll(
        mut self,
        scroll: impl Fn(&ScrollEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_scroll = Some(Rc::new(scroll));
        self
    }

    pub fn under(mut self, under: impl IntoElement) -> Self {
        self.under = Some(under.into_any_element());
        self
    }

    pub fn day(mut self, day: GTimeDay) -> Self {
        self.days.push(day);
        self
    }
}

impl RenderOnce for GTimeGrid {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let shown = self.shown.unwrap_or(self.days.len()).max(1);
        let part = 1. / shown as f32;
        let from = self.from;
        let place = |rank: usize| relative((from + rank as f32) * part);
        let row = |skip: usize| {
            let lines = self.days.iter().skip(skip).take(shown);
            match lines.map(|day| day.all_day.len()).max().unwrap_or(0) {
                0 => 0.,
                lines => lines as f32 * (EVENT + 2.) + 4.,
            }
        };
        let whole_height = if self.days.len() > shown {
            row(0) + (row(1) - row(0)) * -from
        } else {
            row(0)
        };
        let strip = || {
            div()
                .relative()
                .flex_1()
                .min_w_0()
                .h_full()
                .overflow_hidden()
        };
        let slot = |rank: usize| div().absolute().top_0().left(place(rank)).w(relative(part));
        let (mut heads, mut whole) = (strip(), strip());
        let line = |h: u32| {
            div()
                .absolute()
                .top(px(h as f32 * HOUR))
                .left_0()
                .right_0()
                .h(px(1.))
                .bg(alpha(colors.text_primary, 0.07))
        };
        let mut columns = strip()
            .h(px(24. * HOUR))
            .children(self.under)
            .children((0..24).map(line));
        for (rank, day) in self.days.into_iter().enumerate() {
            heads = heads.child(
                slot(rank)
                    .id(day.id)
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(2.))
                    .child(
                        div()
                            .g_text(text::CAPTION_2)
                            .text_color(colors.text_discret)
                            .child(day.name),
                    )
                    .child(
                        div()
                            .size(px(28.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .g_text(text::TITLE_3)
                            .map(|number| {
                                if day.today {
                                    number.bg(colors.accent).text_color(white(1.))
                                } else {
                                    number.text_color(colors.text_primary)
                                }
                            })
                            .child(day.number),
                    )
                    .when_some(day.click, |head, click| {
                        head.cursor_pointer()
                            .on_click(move |event, window, cx| click(event, window, cx))
                    }),
            );
            whole = whole.child(
                slot(rank)
                    .px(px(2.))
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .children(
                        day.all_day
                            .into_iter()
                            .map(|event| div().h(px(EVENT)).child(event)),
                    ),
            );
            columns = columns.child(
                slot(rank)
                    .h(px(24. * HOUR))
                    .border_l_1()
                    .border_color(alpha(colors.text_primary, 0.08))
                    .children(day.events.into_iter().map(|placed| {
                        div()
                            .absolute()
                            .top(px(placed.top + 1.))
                            .h(px(placed.height - 2.))
                            .left(relative(placed.left))
                            .w(relative(placed.width))
                            .px(px(2.))
                            .child(
                                div()
                                    .size_full()
                                    .rounded(px(6.))
                                    .when(placed.over, |ground| ground.bg(colors.surface))
                                    .child(placed.event),
                            )
                    }))
                    .children(day.now.map(|hour| {
                        let color = if day.today {
                            colors.error_text
                        } else {
                            alpha(colors.error_text, 0.3)
                        };
                        div()
                            .absolute()
                            .top(px(hour * HOUR - 4.))
                            .left_0()
                            .right_0()
                            .h(px(8.))
                            .flex()
                            .items_center()
                            .when(day.today, |now| now.child(GDot::new().color(color)))
                            .child(div().flex_1().h(px(1.5)).bg(color))
                    })),
            );
        }
        let hours = div()
            .relative()
            .flex_none()
            .w(px(HOURS))
            .h(px(24. * HOUR))
            .children((1..24).map(|h| {
                div()
                    .absolute()
                    .top(px(h as f32 * HOUR - 8.))
                    .right(px(8.))
                    .g_text(text::CAPTION_2)
                    .text_color(colors.text_discret)
                    .child((self.hour)(h))
            }));
        let head = div()
            .id(SharedString::from(format!("{}-days", self.id)))
            .flex()
            .flex_none()
            .h(px(HEADS + 14.))
            .pt(px(8.))
            .pb(px(6.))
            .when_some(self.on_scroll.clone(), |head, scroll| {
                head.on_scroll(move |event, window, cx| scroll(event, window, cx))
            })
            .child(div().w(px(HOURS)).flex_none())
            .child(heads);
        let grid = div()
            .id(SharedString::from(format!("{}-hours", self.id)))
            .flex()
            .pb(px(24.))
            .when_some(self.on_scroll, |grid, scroll| {
                grid.on_scroll(move |event, window, cx| scroll(event, window, cx))
            })
            .child(hours)
            .child(columns);
        div()
            .flex()
            .flex_col()
            .size_full()
            .child(head)
            .when(whole_height > 0., |page| {
                page.child(
                    div()
                        .flex()
                        .flex_none()
                        .h(px(whole_height))
                        .overflow_hidden()
                        .border_b_1()
                        .border_color(alpha(colors.text_primary, 0.1))
                        .child(
                            div()
                                .w(px(HOURS))
                                .flex_none()
                                .pr(px(8.))
                                .flex()
                                .justify_end()
                                .g_text(text::CAPTION_2)
                                .text_color(colors.text_discret)
                                .child(self.all_day),
                        )
                        .child(whole),
                )
            })
            .child(
                div()
                    .id(self.id)
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .restrict_scroll_to_axis()
                    .track_scroll(&self.scroll)
                    .child(grid),
            )
    }
}
