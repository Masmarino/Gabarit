use gpui::{
    App, ClickEvent, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};

use super::{GWeatherSymbol, rain_text};
use crate::hover::GHover;
use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::{radius, text};

/// A coming day in a list: its date, its weather in words, its highest and lowest temperature.
#[derive(IntoElement)]
pub struct GForecastRow {
    id: ElementId,
    name: SharedString,
    date: SharedString,
    symbol: SharedString,
    note: SharedString,
    rain: SharedString,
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
            high: high.into(),
            low: low.into(),
            on_click: Box::new(on_click),
        }
    }

    /// The chance of rain, after the note.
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
        let line = || div().flex().items_baseline().gap(px(6.)).truncate();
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
            .child(GWeatherSymbol::new(self.symbol, 36.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        line()
                            .child(
                                div()
                                    .text_size(px(15.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(self.name),
                            )
                            .child(div().text_color(secondary).child(self.date)),
                    )
                    .child(
                        line()
                            .text_size(px(14.))
                            .child(div().text_color(secondary).child(self.note))
                            .child(
                                div()
                                    .text_color(rain_text(cx))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(self.rain),
                            ),
                    ),
            )
            .child(
                div()
                    .g_text(text::TITLE)
                    .line_height(px(28.))
                    .child(self.high),
            )
            .child(
                div()
                    .w(px(34.))
                    .flex()
                    .justify_end()
                    .g_text(text::TITLE_2)
                    .text_size(px(18.))
                    .text_color(secondary)
                    .child(self.low),
            )
    }
}
