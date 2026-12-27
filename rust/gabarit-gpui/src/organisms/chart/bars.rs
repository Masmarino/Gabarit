use super::color::{GChartColor, Inks};
use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::{radius, text};
use gpui::{
    App, InteractiveElement, IntoElement, ParentElement, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, Styled, Window, div, px, relative,
};

#[derive(IntoElement)]
pub struct GColumns {
    label: SharedString,
    values: Vec<f32>,
    color: GChartColor,
    height: f32,
    dark: bool,
}

impl GColumns {
    pub fn new(label: impl Into<SharedString>, values: Vec<f32>, color: GChartColor) -> Self {
        GColumns {
            label: label.into(),
            values,
            color,
            height: 56.,
            dark: false,
        }
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn on_dark(mut self) -> Self {
        self.dark = true;
        self
    }
}

impl RenderOnce for GColumns {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let inks = Inks::of(self.dark, cx);
        let color = self.color.on_ground(self.dark || cx.theme().is_dark());
        div()
            .id(SharedString::from(format!("columns-{}", self.label)))
            .role(Role::Image)
            .aria_label(self.label)
            .w_full()
            .h(px(self.height))
            .flex()
            .gap(px(3.))
            .children(self.values.into_iter().map(move |v| {
                let v = if v.is_finite() { v.clamp(0., 1.) } else { 0. };
                div()
                    .flex_1()
                    .h_full()
                    .flex()
                    .flex_col()
                    .justify_end()
                    .rounded(px(radius::XS))
                    .overflow_hidden()
                    .bg(inks.track)
                    .child(
                        div()
                            .w_full()
                            .h(relative(v))
                            .min_h(px(2.))
                            .rounded(px(radius::XS))
                            .bg(color),
                    )
            }))
    }
}

#[derive(IntoElement)]
pub struct GSegmentedBar {
    label: SharedString,
    parts: Vec<(f32, GChartColor)>,
    height: f32,
    dark: bool,
}

impl GSegmentedBar {
    pub fn new(label: impl Into<SharedString>, parts: Vec<(f32, GChartColor)>) -> Self {
        GSegmentedBar {
            label: label.into(),
            parts,
            height: 10.,
            dark: false,
        }
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn on_dark(mut self) -> Self {
        self.dark = true;
        self
    }
}

impl RenderOnce for GSegmentedBar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let inks = Inks::of(self.dark, cx);
        let dark = self.dark || cx.theme().is_dark();
        div()
            .id(SharedString::from(format!("bar-{}", self.label)))
            .role(Role::Image)
            .aria_label(self.label)
            .w_full()
            .h(px(self.height))
            .rounded_full()
            .overflow_hidden()
            .bg(inks.track)
            .flex()
            .gap(px(2.))
            .children(self.parts.into_iter().filter(|(share, _)| *share > 0.).map(
                move |(share, color)| {
                    div()
                        .h_full()
                        .flex_shrink(1.)
                        .w(relative(share.min(1.)))
                        .min_w(px(2.))
                        .rounded(px(2.))
                        .bg(color.on_ground(dark))
                },
            ))
    }
}

#[derive(IntoElement)]
pub struct GLegendRow {
    color: Option<GChartColor>,
    title: SharedString,
    value: SharedString,
    dense: bool,
}

impl GLegendRow {
    pub fn dense(mut self) -> Self {
        self.dense = true;
        self
    }

    pub fn new(title: impl Into<SharedString>, value: impl Into<SharedString>) -> Self {
        GLegendRow {
            color: None,
            title: title.into(),
            value: value.into(),
            dense: false,
        }
    }

    pub fn color(mut self, color: GChartColor) -> Self {
        self.color = Some(color);
        self
    }
}

impl RenderOnce for GLegendRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        div()
            .w_full()
            .min_h(px(if self.dense { 19. } else { 24. }))
            .flex()
            .items_center()
            .gap(px(8.))
            .g_text(if self.dense {
                text::CAPTION
            } else {
                text::CALLOUT
            })
            .children(
                self.color
                    .map(|c| div().flex_none().size(px(8.)).rounded_full().bg(c.on(cx))),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_color(colors.text_secondary)
                    .child(self.title),
            )
            .child(
                div()
                    .flex_none()
                    .text_color(colors.text_primary)
                    .child(self.value),
            )
    }
}

#[derive(IntoElement)]
pub struct GUsageRow {
    lead: gpui::AnyElement,
    title: SharedString,
    value: SharedString,
    share: Option<(f32, GChartColor)>,
    dense: bool,
}

impl GUsageRow {
    pub fn dense(mut self) -> Self {
        self.dense = true;
        self
    }

    pub fn new(
        lead: impl IntoElement,
        title: impl Into<SharedString>,
        value: impl Into<SharedString>,
    ) -> Self {
        GUsageRow {
            lead: lead.into_any_element(),
            title: title.into(),
            value: value.into(),
            share: None,
            dense: false,
        }
    }

    pub fn share(mut self, share: f32, color: GChartColor) -> Self {
        self.share = Some((share, color));
        self
    }
}

impl RenderOnce for GUsageRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let bar = self.share.map(|(share, color)| {
            GSegmentedBar::new(self.title.clone(), vec![(share, color)]).height(4.)
        });
        div()
            .w_full()
            .min_h(px(if self.dense { 22. } else { 28. }))
            .flex()
            .items_center()
            .gap(px(8.))
            .g_text(if self.dense {
                text::CAPTION
            } else {
                text::CALLOUT
            })
            .child(
                div()
                    .flex_none()
                    .size(px(18.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(self.lead),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_color(colors.text_primary)
                    .child(self.title),
            )
            .children(bar.map(|b| div().flex_none().w(px(64.)).child(b)))
            .child(
                div()
                    .flex_none()
                    .min_w(px(64.))
                    .flex()
                    .justify_end()
                    .text_color(colors.text_secondary)
                    .child(self.value),
            )
    }
}
