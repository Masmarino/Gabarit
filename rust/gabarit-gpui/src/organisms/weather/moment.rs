use gpui::{
    App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, StatefulInteractiveElement, Styled, Window, div, prelude::*, px,
};

use super::{GWeatherSymbol, GWeatherTone};
use crate::hover::GHover;
use crate::theme::{ActiveTheme, GTextExt, hsla};
use crate::tokens::{radius, text};

/// A part of the day on the colour of its weather. Choosing it shows its hours.
#[derive(IntoElement)]
pub struct GMomentCard {
    id: ElementId,
    name: SharedString,
    value: SharedString,
    symbol: SharedString,
    note: SharedString,
    chosen: bool,
    on_click: Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>,
}

impl GMomentCard {
    pub fn new(
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        value: impl Into<SharedString>,
        symbol: impl Into<SharedString>,
        note: impl Into<SharedString>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        GMomentCard {
            id: id.into(),
            name: name.into(),
            value: value.into(),
            symbol: symbol.into(),
            note: note.into(),
            chosen: false,
            on_click: Box::new(on_click),
        }
    }

    pub fn chosen(mut self, chosen: bool) -> Self {
        self.chosen = chosen;
        self
    }
}

impl RenderOnce for GMomentCard {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let ground = GWeatherTone::of(&self.symbol).ground(theme.is_dark());
        let accent = theme.colors.accent_text;
        div()
            .id(self.id)
            .role(Role::Tab)
            .aria_label(SharedString::from(format!(
                "{}, {}, {}",
                self.name, self.value, self.note
            )))
            .aria_selected(self.chosen)
            .flex_1()
            .min_w_0()
            .p(px(14.))
            .flex()
            .flex_col()
            .rounded(px(radius::GLASS))
            .bg(hsla(ground))
            .border_2()
            .border_color(gpui::transparent_black())
            .when(self.chosen, |d| d.border_color(accent))
            .when(!self.chosen, |d| d.hover_ring(cx))
            .cursor_pointer()
            .on_click(self.on_click)
            .child(
                div()
                    .g_text(text::HEADLINE)
                    .text_size(px(14.))
                    .truncate()
                    .child(self.name),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .my(px(4.))
                    .child(
                        div()
                            .g_text(text::DISPLAY)
                            .text_size(px(40.))
                            .line_height(px(48.))
                            .child(self.value),
                    )
                    .child(GWeatherSymbol::new(self.symbol, 48.)),
            )
            .child(
                div()
                    .g_text(text::BODY)
                    .text_size(px(14.))
                    .truncate()
                    .child(self.note),
            )
    }
}
