use gpui::{
    App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div,
    prelude::*, px,
};

use super::{GWeatherSymbol, rain_text};
use crate::glass::{GGlassDensity, GMaterial, panel};
use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::{radius, text};

pub struct GForecastHour {
    name: SharedString,
    symbol: SharedString,
    value: SharedString,
    rain: SharedString,
    current: bool,
}

impl GForecastHour {
    /// `rain`: empty when there is nothing to say.
    pub fn new(
        name: impl Into<SharedString>,
        symbol: impl Into<SharedString>,
        value: impl Into<SharedString>,
        rain: impl Into<SharedString>,
    ) -> Self {
        GForecastHour {
            name: name.into(),
            symbol: symbol.into(),
            value: value.into(),
            rain: rain.into(),
            current: false,
        }
    }

    pub fn current(mut self, current: bool) -> Self {
        self.current = current;
        self
    }
}

/// A few hours side by side, on one card.
#[derive(IntoElement)]
pub struct GForecastHours(Vec<GForecastHour>);

impl GForecastHours {
    pub fn new(hours: Vec<GForecastHour>) -> Self {
        GForecastHours(hours)
    }
}

impl RenderOnce for GForecastHours {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (accent, rain) = (cx.theme().colors.accent_text, rain_text(cx));
        let wet = self.0.iter().any(|hour| !hour.rain.is_empty());
        panel(
            GMaterial::content(GGlassDensity::Regular),
            radius::GLASS,
            cx,
        )
        .flex()
        .py(px(14.))
        .px(px(8.))
        .children(self.0.into_iter().map(|hour| {
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(4.))
                .g_text(text::BODY)
                .text_size(px(14.))
                .child(
                    div()
                        .when(hour.current, |d| {
                            d.font_weight(FontWeight::SEMIBOLD).text_color(accent)
                        })
                        .child(hour.name),
                )
                .child(GWeatherSymbol::new(hour.symbol, 34.))
                .child(
                    div()
                        .g_text(text::TITLE)
                        .line_height(px(26.))
                        .child(hour.value),
                )
                .when(wet, |d| {
                    d.child(
                        div()
                            .h(px(18.))
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rain)
                            .child(hour.rain),
                    )
                })
        }))
    }
}
