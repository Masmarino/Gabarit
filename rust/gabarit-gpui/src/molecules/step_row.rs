use gpui::{
    App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, prelude::*, px,
};

use crate::assets::icon;
use crate::atoms::icon_tile::GIconTile;
use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::text;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GStepState {
    Waiting,
    Running,
    Done,
    Skipped,
}

#[derive(IntoElement)]
pub struct GStepRow {
    number: u32,
    state: Option<GStepState>,
    title: SharedString,
    detail: Option<SharedString>,
}

impl GStepRow {
    pub fn numbered(number: u32, title: impl Into<SharedString>) -> Self {
        GStepRow {
            number,
            state: None,
            title: title.into(),
            detail: None,
        }
    }

    pub fn state(state: GStepState, title: impl Into<SharedString>) -> Self {
        GStepRow {
            number: 0,
            state: Some(state),
            title: title.into(),
            detail: None,
        }
    }

    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }
}

impl RenderOnce for GStepRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let (mark, style, ink) = match self.state {
            None => (
                GIconTile::text(self.number.to_string())
                    .size(26.)
                    .tint(colors.accent_text)
                    .ground(colors.track)
                    .into_any_element(),
                text::HEADLINE,
                colors.text_primary,
            ),
            Some(state) => (
                match state {
                    GStepState::Done => {
                        icon("check-circle", px(18.), colors.accent).into_any_element()
                    }
                    GStepState::Running => {
                        icon("sparkle", px(18.), colors.accent).into_any_element()
                    }
                    GStepState::Skipped => {
                        icon("minus", px(18.), colors.text_secondary).into_any_element()
                    }
                    GStepState::Waiting => div()
                        .size(px(16.))
                        .m(px(1.))
                        .rounded_full()
                        .border_1()
                        .border_color(colors.hairline)
                        .into_any_element(),
                },
                text::BODY,
                if matches!(state, GStepState::Done | GStepState::Running) {
                    colors.text_primary
                } else {
                    colors.text_secondary
                },
            ),
        };
        div()
            .flex()
            .gap(px(12.))
            .map(|row| {
                if self.detail.is_some() {
                    row.items_start()
                } else {
                    row.items_center()
                }
            })
            .child(mark)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(div().g_text(style).text_color(ink).child(self.title))
                    .children(self.detail.map(|detail| {
                        div()
                            .g_text(text::CALLOUT)
                            .text_color(colors.text_secondary)
                            .child(detail)
                    })),
            )
    }
}
