use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled, Window, div,
    linear_color_stop, linear_gradient, prelude::*, px,
};

use super::temperature_color;
use crate::hover::GHover;
use crate::theme::{ActiveTheme, GTextExt, alpha};
use crate::tokens::{radius, text};

const TRACK: f32 = 116.;
const LABEL: f32 = 20.;

pub struct GWeekDay {
    name: SharedString,
    spoken: SharedString,
    low: f32,
    high: f32,
    symbol: Option<AnyElement>,
}

impl GWeekDay {
    /// A short name for the eye, the whole day for a screen reader.
    pub fn new(
        name: impl Into<SharedString>,
        spoken: impl Into<SharedString>,
        low: f32,
        high: f32,
    ) -> Self {
        GWeekDay {
            name: name.into(),
            spoken: spoken.into(),
            low,
            high,
            symbol: None,
        }
    }

    pub fn symbol(mut self, symbol: impl IntoElement) -> Self {
        self.symbol = Some(symbol.into_any_element());
        self
    }
}

/// The days side by side, each from its lowest to its highest temperature on one scale.
#[derive(IntoElement)]
pub struct GWeekBars {
    id: SharedString,
    days: Vec<GWeekDay>,
    selected: usize,
    on_select: Rc<dyn Fn(usize, &mut Window, &mut App)>,
}

impl GWeekBars {
    pub fn new(
        id: impl Into<SharedString>,
        days: Vec<GWeekDay>,
        selected: usize,
        on_select: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        GWeekBars {
            id: id.into(),
            days,
            selected,
            on_select: Rc::new(on_select),
        }
    }
}

impl RenderOnce for GWeekBars {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let dark = cx.theme().is_dark();
        let low = self.days.iter().map(|d| d.low).fold(f32::MAX, f32::min);
        let high = self.days.iter().map(|d| d.high).fold(f32::MIN, f32::max);
        let bar = TRACK - 2. * LABEL;
        let step = bar / (high - low).max(1.);
        let selected = self.selected;
        div()
            .flex()
            .gap(px(2.))
            .children(self.days.into_iter().enumerate().map(|(at, day)| {
                let on_select = self.on_select.clone();
                let chosen = at == selected;
                let top = LABEL + (high - day.high) * step;
                let length = ((day.high - day.low) * step).max(10.);
                let degrees = |value: f32| {
                    div()
                        .absolute()
                        .w_full()
                        .flex()
                        .justify_center()
                        .g_text(text::CAPTION)
                        .child(format!("{value:.0}°"))
                };
                div()
                    .id(ElementId::from((
                        ElementId::from(self.id.clone()),
                        SharedString::from(at.to_string()),
                    )))
                    .role(Role::Tab)
                    .aria_label(day.spoken)
                    .aria_selected(chosen)
                    .flex_1()
                    .min_w_0()
                    .py(px(10.))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(6.))
                    .rounded(px(radius::GLASS))
                    .when(chosen, |d| d.bg(alpha(colors.text_primary, 0.07)))
                    .when(!chosen, |d| d.hover_veil(cx))
                    .cursor_pointer()
                    .on_click(move |_, window, cx| on_select(at, window, cx))
                    .child(
                        div()
                            .relative()
                            .w_full()
                            .h(px(TRACK))
                            .child(
                                degrees(day.high)
                                    .top(px(top - LABEL))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child(
                                div()
                                    .absolute()
                                    .top(px(top))
                                    .w_full()
                                    .flex()
                                    .justify_center()
                                    .child(div().w(px(10.)).h(px(length)).rounded(px(5.)).bg(
                                        linear_gradient(
                                            180.,
                                            linear_color_stop(
                                                temperature_color(day.high, dark),
                                                0.,
                                            ),
                                            linear_color_stop(temperature_color(day.low, dark), 1.),
                                        ),
                                    )),
                            )
                            .child(
                                degrees(day.low)
                                    .top(px(top + length + 3.))
                                    .text_color(colors.text_secondary),
                            ),
                    )
                    .children(day.symbol)
                    .child(
                        div()
                            .g_text(text::CAPTION)
                            .when(chosen, |d| d.font_weight(FontWeight::SEMIBOLD))
                            .child(day.name),
                    )
            }))
    }
}
