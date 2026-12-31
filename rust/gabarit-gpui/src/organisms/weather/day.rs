use std::rc::Rc;

use gpui::{
    App, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, StatefulInteractiveElement, Styled, Window, div, prelude::*, px, relative,
};

use super::{GSky, GSkyRibbon, GWeatherSymbol, rain_text};
use crate::corners::{self, GCorners};
use crate::glass::{GGlassDensity, GMaterial, panel};
use crate::hover::GHover;
use crate::theme::{ActiveTheme, GTextExt, alpha, hsla};
use crate::tokens::{radius, text};

/// A part of the day: its temperature, its weather, and its sky hour after hour.
pub struct GDayMoment {
    name: SharedString,
    value: SharedString,
    symbol: SharedString,
    sky: Vec<SharedString>,
}

impl GDayMoment {
    pub fn new(
        name: impl Into<SharedString>,
        value: impl Into<SharedString>,
        symbol: impl Into<SharedString>,
        sky: Vec<SharedString>,
    ) -> Self {
        GDayMoment {
            name: name.into(),
            value: value.into(),
            symbol: symbol.into(),
            sky,
        }
    }
}

pub struct GForecastHour {
    name: SharedString,
    symbol: SharedString,
    value: SharedString,
    rain: Option<(f32, SharedString)>,
    current: bool,
}

impl GForecastHour {
    pub fn new(
        name: impl Into<SharedString>,
        symbol: impl Into<SharedString>,
        value: impl Into<SharedString>,
    ) -> Self {
        GForecastHour {
            name: name.into(),
            symbol: symbol.into(),
            value: value.into(),
            rain: None,
            current: false,
        }
    }

    /// The chance of rain, from 0 to 1, and in words. The hour fills with it.
    pub fn rain(mut self, chance: f32, label: impl Into<SharedString>) -> Self {
        self.rain = Some((chance.clamp(0., 1.), label.into()));
        self
    }

    pub fn current(mut self, current: bool) -> Self {
        self.current = current;
        self
    }
}

type Choose = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// A day on one card: its parts side by side, then the hours of the chosen one.
#[derive(IntoElement)]
pub struct GDayForecast {
    id: SharedString,
    moments: Vec<GDayMoment>,
    chosen: usize,
    note: SharedString,
    hours: Vec<GForecastHour>,
    on_choose: Choose,
}

impl GDayForecast {
    pub fn new(
        id: impl Into<SharedString>,
        moments: Vec<GDayMoment>,
        chosen: usize,
        on_choose: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        GDayForecast {
            id: id.into(),
            moments,
            chosen,
            note: SharedString::default(),
            hours: Vec::new(),
            on_choose: Rc::new(on_choose),
        }
    }

    /// What to know about the chosen part, and its hours.
    pub fn detail(mut self, note: impl Into<SharedString>, hours: Vec<GForecastHour>) -> Self {
        self.note = note.into();
        self.hours = hours;
        self
    }
}

impl RenderOnce for GDayForecast {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let dark = cx.theme().is_dark();
        let colors = cx.theme().colors;
        let (ink, accent, rain) = (colors.text_primary, colors.accent_text, rain_text(cx));
        let secondary = colors.text_secondary;
        let water = alpha(hsla(GSky::Rain.band(dark)), 0.26);
        let wet = self.hours.iter().any(|hour| hour.rain.is_some());
        let (id, chosen, on_choose) = (self.id, self.chosen, self.on_choose);
        let moments = self.moments.into_iter().enumerate().map(|(at, moment)| {
            let on_choose = on_choose.clone();
            div()
                .id(ElementId::NamedInteger(id.clone(), at as u64))
                .role(Role::Tab)
                .aria_label(SharedString::from(format!(
                    "{}, {}",
                    moment.name, moment.value
                )))
                .aria_selected(at == chosen)
                .flex_1()
                .min_w_0()
                .px(px(12.))
                .py(px(10.))
                .rounded(px(radius::ROW))
                .when(at == chosen, |d| d.bg(alpha(ink, 0.07)))
                .when(at != chosen, |d| d.hover_veil(cx))
                .cursor_pointer()
                .on_click(move |_, window, cx| on_choose(at, window, cx))
                .child(
                    div()
                        .g_text(text::BODY)
                        .text_size(px(12.))
                        .truncate()
                        .map(|d| match at == chosen {
                            true => d.font_weight(FontWeight::SEMIBOLD),
                            false => d.text_color(secondary),
                        })
                        .child(moment.name),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(9.))
                        .pt(px(3.))
                        .pb(px(8.))
                        .child(
                            div()
                                .g_text(text::DISPLAY)
                                .text_size(px(22.))
                                .line_height(px(28.))
                                .child(moment.value),
                        )
                        .child(GWeatherSymbol::new(moment.symbol, 28.)),
                )
                .child(GSkyRibbon::new(moment.sky, 11.))
        });
        let moments = div().flex().gap(px(4.)).children(moments);
        let hours = self.hours.into_iter().map(|hour| {
            let chance = hour.rain.as_ref().map_or(0., |(chance, _)| *chance);
            // The water carries the corners it touches.
            let filled = if chance > 0.9 {
                corners::in_column(0, 1, radius::ROW)
            } else {
                corners::bottom(radius::ROW)
            };
            div()
                .relative()
                .flex_1()
                .min_w_0()
                .py(px(8.))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(3.))
                .rounded(px(radius::ROW))
                .bg(alpha(ink, 0.04))
                .g_text(text::BODY)
                .text_size(px(12.))
                .when(chance > 0., |d| {
                    d.child(
                        div()
                            .absolute()
                            .left_0()
                            .bottom_0()
                            .w_full()
                            .h(relative(chance))
                            .corners(filled)
                            .bg(water),
                    )
                })
                .child(
                    div()
                        .relative()
                        .map(|d| match hour.current {
                            true => d.font_weight(FontWeight::SEMIBOLD).text_color(accent),
                            false => d.text_color(secondary),
                        })
                        .child(hour.name),
                )
                .child(
                    div()
                        .relative()
                        .child(GWeatherSymbol::new(hour.symbol, 23.)),
                )
                .child(
                    div()
                        .relative()
                        .g_text(text::TITLE_3)
                        .text_size(px(14.))
                        .line_height(px(18.))
                        .child(hour.value),
                )
                .when(wet, |d| {
                    d.child(
                        div()
                            .relative()
                            .h(px(15.))
                            .text_size(px(11.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rain)
                            .children(hour.rain.map(|(_, label)| label)),
                    )
                })
        });
        let detail = div()
            .px(px(12.))
            .pt(px(14.))
            .pb(px(6.))
            .child(
                div()
                    .pb(px(10.))
                    .g_text(text::HEADLINE)
                    .text_size(px(14.))
                    .child(self.note),
            )
            .child(div().flex().gap(px(8.)).children(hours));
        panel(
            GMaterial::content(GGlassDensity::Regular),
            radius::GLASS,
            cx,
        )
        .p(px(8.))
        .child(moments)
        .child(detail)
    }
}
