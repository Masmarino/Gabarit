use gpui::{
    App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, prelude::*, px,
};

use crate::assets::icon;
use crate::glass::{GGlassDensity, GMaterial, panel};
use crate::theme::{ActiveTheme, GTextExt, alpha};
use crate::tokens::{radius, text};

pub struct GWeatherFigure {
    icon: SharedString,
    title: SharedString,
    value: SharedString,
    note: SharedString,
}

impl GWeatherFigure {
    pub fn new(
        icon: impl Into<SharedString>,
        title: impl Into<SharedString>,
        value: impl Into<SharedString>,
        note: impl Into<SharedString>,
    ) -> Self {
        GWeatherFigure {
            icon: icon.into(),
            title: title.into(),
            value: value.into(),
            note: note.into(),
        }
    }
}

/// Measures in a grid: each one large, with a word to understand it.
#[derive(IntoElement)]
pub struct GWeatherFigures {
    figures: Vec<GWeatherFigure>,
    columns: usize,
}

impl GWeatherFigures {
    pub fn new(figures: Vec<GWeatherFigure>, columns: usize) -> Self {
        GWeatherFigures {
            figures,
            columns: columns.max(1),
        }
    }
}

impl RenderOnce for GWeatherFigures {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let line = alpha(colors.text_primary, 0.09);
        let columns = self.columns;
        let mut figures = self.figures.into_iter().peekable();
        let mut rows = Vec::new();
        while figures.peek().is_some() {
            let mut row: Vec<Option<GWeatherFigure>> =
                figures.by_ref().take(columns).map(Some).collect();
            row.resize_with(columns, || None);
            rows.push(
                div()
                    .flex()
                    .children(row.into_iter().enumerate().map(|(at, figure)| {
                        div()
                            .flex_1()
                            .min_w_0()
                            .px(px(18.))
                            .py(px(12.))
                            .border_color(line)
                            .when(at > 0, |d| d.border_l_1())
                            .g_text(text::BODY)
                            .children(figure.map(|figure| {
                                div()
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(px(7.))
                                            .text_size(px(14.))
                                            .text_color(colors.text_secondary)
                                            .child(icon(
                                                &figure.icon,
                                                px(18.),
                                                colors.text_secondary,
                                            ))
                                            .child(figure.title),
                                    )
                                    .child(
                                        div()
                                            .g_text(text::TITLE)
                                            .line_height(px(32.))
                                            .whitespace_nowrap()
                                            .child(figure.value),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(14.))
                                            .text_color(colors.text_secondary)
                                            .child(figure.note),
                                    )
                            }))
                    })),
            );
        }
        panel(
            GMaterial::content(GGlassDensity::Regular),
            radius::GLASS,
            cx,
        )
        .py(px(6.))
        .children(rows)
    }
}
