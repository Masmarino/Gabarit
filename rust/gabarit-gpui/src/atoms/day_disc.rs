use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, FontWeight, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, Styled, Window, div, prelude::*, px, white,
};

use crate::button::ClickHandler;
use crate::hover::GHover;
use crate::keyboard::GReachable;
use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::text;

#[derive(IntoElement)]
pub struct GDayDisc {
    id: ElementId,
    label: SharedString,
    number: u32,
    chosen: bool,
    today: bool,
    outside: bool,
    click: Option<ClickHandler>,
}

impl GDayDisc {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, number: u32) -> Self {
        GDayDisc {
            id: id.into(),
            label: label.into(),
            number,
            chosen: false,
            today: false,
            outside: false,
            click: None,
        }
    }

    pub fn chosen(mut self, chosen: bool) -> Self {
        self.chosen = chosen;
        self
    }

    pub fn today(mut self, today: bool) -> Self {
        self.today = today;
        self
    }

    pub fn outside(mut self, outside: bool) -> Self {
        self.outside = outside;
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

impl RenderOnce for GDayDisc {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(self.label)
            .aria_selected(self.chosen)
            .reachable(cx)
            .size(px(28.))
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .g_text(text::CALLOUT)
            .cursor_pointer()
            .map(|day| match (self.chosen, self.today, self.outside) {
                (true, _, _) => day
                    .bg(colors.accent)
                    .text_color(white())
                    .font_weight(FontWeight::SEMIBOLD),
                (_, true, _) => day
                    .hover_veil_of(colors.row_hover)
                    .text_color(colors.accent_text)
                    .font_weight(FontWeight::SEMIBOLD),
                (_, _, outside) => day.hover_veil_of(colors.row_hover).text_color(if outside {
                    colors.text_discret
                } else {
                    colors.text_primary
                }),
            })
            .when_some(self.click, |day, click| {
                day.on_click(move |event, window, cx| click(event, window, cx))
            })
            .child(self.number.to_string())
    }
}
