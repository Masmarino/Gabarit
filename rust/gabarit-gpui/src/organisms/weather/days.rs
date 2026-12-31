use gpui::{
    App, ClickEvent, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled, Window, div, prelude::*,
    px,
};

use super::{GSkyRibbon, GWeatherSymbol, rain_text};
use crate::hover::GHover;
use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::{radius, text};

/// A coming day in a list: its date, its weather in words, its sky from morning to night, its highest and lowest temperature.
#[derive(IntoElement)]
pub struct GForecastRow {
    id: ElementId,
    name: SharedString,
    date: SharedString,
    symbol: SharedString,
    note: SharedString,
    rain: SharedString,
    sky: Vec<SharedString>,
    high: SharedString,
    low: SharedString,
    on_click: Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>,
}

impl GForecastRow {
    pub fn new(
        id: impl Into<ElementId>,
        (name, date): (impl Into<SharedString>, impl Into<SharedString>),
        symbol: impl Into<SharedString>,
        note: impl Into<SharedString>,
        (high, low): (impl Into<SharedString>, impl Into<SharedString>),
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        GForecastRow {
            id: id.into(),
            name: name.into(),
            date: date.into(),
            symbol: symbol.into(),
            note: note.into(),
            rain: SharedString::default(),
            sky: Vec::new(),
            high: high.into(),
            low: low.into(),
            on_click: Box::new(on_click),
        }
    }

    /// The symbols of its parts.
    pub fn sky(mut self, sky: Vec<SharedString>) -> Self {
        self.sky = sky;
        self
    }

    /// The chance of rain, above its sky.
    pub fn rain(mut self, rain: impl Into<SharedString>) -> Self {
        self.rain = rain.into();
        self
    }
}

impl RenderOnce for GForecastRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let secondary = cx.theme().colors.text_secondary;
        let said = [
            &self.name, &self.date, &self.note, &self.rain, &self.high, &self.low,
        ]
        .map(|part| part.to_string())
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(", ");
        div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(SharedString::from(said))
            .w_full()
            .px(px(8.))
            .py(px(7.))
            .flex()
            .items_center()
            .gap(px(12.))
            .rounded(px(radius::ROW))
            .hover_veil(cx)
            .cursor_pointer()
            .on_click(self.on_click)
            .g_text(text::BODY)
            .text_size(px(12.))
            .child(GWeatherSymbol::new(self.symbol, 28.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_baseline()
                            .gap_x(px(6.))
                            // A date that does not fit wraps out of sight, whole.
                            .h(px(20.))
                            .line_height(px(20.))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .child(
                                div()
                                    .text_size(px(14.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(self.name),
                            )
                            .child(div().text_color(secondary).child(self.date)),
                    )
                    .child(div().truncate().text_color(secondary).child(self.note)),
            )
            .child(
                div()
                    .flex_none()
                    .w(px(70.))
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .when(!self.rain.is_empty(), |d| {
                        d.child(
                            div()
                                .text_size(px(11.))
                                .line_height(px(14.))
                                .text_color(rain_text(cx))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(self.rain),
                        )
                    })
                    .child(GSkyRibbon::new(self.sky, 7.)),
            )
            .child(
                div()
                    .w(px(34.))
                    .flex()
                    .justify_end()
                    .g_text(text::TITLE_2)
                    .text_size(px(16.))
                    .child(self.high),
            )
            .child(
                div()
                    .w(px(26.))
                    .flex()
                    .justify_end()
                    .g_text(text::TITLE_3)
                    .text_size(px(14.))
                    .text_color(secondary)
                    .child(self.low),
            )
    }
}
