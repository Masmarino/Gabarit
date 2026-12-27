use super::color::{GChartColor, Inks};
use crate::atoms::progress::{GRingStyle, paint_ring};
use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::text;
use gpui::{
    App, FontWeight, InteractiveElement, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, StatefulInteractiveElement, Styled, Window, canvas, div, px,
};

#[derive(IntoElement)]
pub struct GGauge {
    label: SharedString,
    parts: Vec<(f32, GChartColor)>,
    value: SharedString,
    size: f32,
    dark: bool,
}

impl GGauge {
    pub fn new(
        label: impl Into<SharedString>,
        share: f32,
        value: impl Into<SharedString>,
        color: GChartColor,
    ) -> Self {
        GGauge {
            label: label.into(),
            parts: vec![(share, color)],
            value: value.into(),
            size: 84.,
            dark: false,
        }
    }

    pub fn parts(mut self, parts: Vec<(f32, GChartColor)>) -> Self {
        self.parts = parts;
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn on_dark(mut self) -> Self {
        self.dark = true;
        self
    }
}

impl RenderOnce for GGauge {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let inks = Inks::of(self.dark, cx);
        let dark = self.dark || cx.theme().is_dark();
        let parts: Vec<_> = self
            .parts
            .iter()
            .map(|(s, c)| (*s, c.on_ground(dark)))
            .collect();
        let (thickness, track) = ((self.size * 0.07).max(3.), inks.track);
        div()
            .id(SharedString::from(format!("gauge-{}", self.label)))
            .role(Role::Image)
            .aria_label(SharedString::from(format!(
                "{} : {}",
                self.label, self.value
            )))
            .flex_none()
            .relative()
            .size(px(self.size))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .child(
                canvas(
                    |_, _, _| {},
                    move |b, _, window, _| {
                        paint_ring(
                            b,
                            GRingStyle {
                                thickness,
                                track,
                                round: false,
                            },
                            &parts,
                            window,
                        )
                    },
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            .child(
                div()
                    .g_text(if self.size >= 72. {
                        text::HEADLINE
                    } else {
                        text::CALLOUT
                    })
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(inks.text)
                    .child(self.value),
            )
            .child(
                div()
                    .g_text(text::CAPTION_2)
                    .text_color(inks.quiet)
                    .child(self.label),
            )
    }
}

#[derive(IntoElement)]
pub struct GRings {
    label: SharedString,
    shares: Vec<(f32, GChartColor)>,
    size: f32,
}

impl GRings {
    pub fn new(label: impl Into<SharedString>, shares: Vec<(f32, GChartColor)>) -> Self {
        GRings {
            label: label.into(),
            shares,
            size: 22.,
        }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for GRings {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let inks = Inks::of(false, cx);
        let dark = cx.theme().is_dark();
        let size = self.size;
        div()
            .id(SharedString::from(format!("rings-{}", self.label)))
            .role(Role::Image)
            .aria_label(self.label)
            .w_full()
            .flex()
            .flex_wrap()
            .justify_center()
            .gap(px(8.))
            .children(self.shares.into_iter().map(move |(share, color)| {
                let (track, part) = (inks.track, [(share, color.on_ground(dark))]);
                canvas(
                    |_, _, _| {},
                    move |b, _, window, _| {
                        paint_ring(
                            b,
                            GRingStyle {
                                thickness: 3.5,
                                track,
                                round: false,
                            },
                            &part,
                            window,
                        )
                    },
                )
                .flex_none()
                .size(px(size))
            }))
    }
}

#[derive(IntoElement)]
pub struct GFigure {
    label: SharedString,
    value: SharedString,
    color: Option<GChartColor>,
}

impl GFigure {
    pub fn new(label: impl Into<SharedString>, value: impl Into<SharedString>) -> Self {
        GFigure {
            label: label.into(),
            value: value.into(),
            color: None,
        }
    }

    pub fn color(mut self, color: GChartColor) -> Self {
        self.color = Some(color);
        self
    }
}

impl RenderOnce for GFigure {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .items_center()
            .child(
                div()
                    .g_text(text::TITLE_3)
                    .text_color(colors.text_primary)
                    .whitespace_nowrap()
                    .child(self.value),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .g_text(text::CAPTION)
                    .text_color(colors.text_secondary)
                    .children(
                        self.color
                            .map(|c| div().size(px(7.)).rounded_full().bg(c.on(cx))),
                    )
                    .child(self.label),
            )
    }
}
