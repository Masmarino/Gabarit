use gpui::{
    App, ClickEvent, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled, Window, div, prelude::*,
    px,
};

use crate::hover::GHover;
use crate::theme::{ActiveTheme, GTextExt, alpha};
use crate::tokens::{radius, text};

/// A measure in one line, which shows itself on the curve above when chosen.
#[derive(IntoElement)]
pub struct GFigureRow {
    id: ElementId,
    title: SharedString,
    value: SharedString,
    note: SharedString,
    chosen: bool,
    on_click: Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>,
}

impl GFigureRow {
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        value: impl Into<SharedString>,
        note: impl Into<SharedString>,
        chosen: bool,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        GFigureRow {
            id: id.into(),
            title: title.into(),
            value: value.into(),
            note: note.into(),
            chosen,
            on_click: Box::new(on_click),
        }
    }
}

impl RenderOnce for GFigureRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        div()
            .id(self.id)
            .role(Role::Tab)
            .aria_label(SharedString::from(format!(
                "{}, {}, {}",
                self.title, self.value, self.note
            )))
            .aria_selected(self.chosen)
            .h(px(40.))
            .px(px(12.))
            .flex()
            .items_center()
            .gap(px(8.))
            .rounded(px(radius::GLASS))
            .g_text(text::CALLOUT)
            .when(self.chosen, |d| d.bg(alpha(colors.text_primary, 0.07)))
            .when(!self.chosen, |d| d.hover_veil(cx))
            .cursor_pointer()
            .on_click(self.on_click)
            .child(
                div()
                    .flex_1()
                    .whitespace_nowrap()
                    .when(self.chosen, |d| d.font_weight(FontWeight::SEMIBOLD))
                    .child(self.title),
            )
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .whitespace_nowrap()
                    .child(self.value),
            )
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .text_color(colors.text_secondary)
                    .child(self.note),
            )
    }
}
