use crate::assets::icon;
use crate::button::ClickHandler;
use crate::hover::GHover;
use crate::keyboard::GReachable;
use crate::theme::{ActiveTheme, GTextExt, alpha};
use crate::tokens::text;
use gpui::{
    App, ClickEvent, ElementId, IntoElement, ParentElement, RenderOnce, Role, SharedString,
    StyleRefinement, Styled, Window, div, prelude::*, px, transparent_black,
};
use std::rc::Rc;

#[derive(IntoElement)]
pub struct GOptionPill {
    id: ElementId,
    label: SharedString,
    chosen: bool,
    click: Option<ClickHandler>,
    style: StyleRefinement,
}

impl GOptionPill {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, chosen: bool) -> Self {
        GOptionPill {
            id: id.into(),
            label: label.into(),
            chosen,
            click: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn on_click(
        mut self,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.click = Some(Rc::new(click));
        self
    }
}

impl Styled for GOptionPill {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for GOptionPill {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let mut pill = div()
            .id(self.id)
            .role(Role::RadioButton)
            .aria_label(self.label.clone())
            .aria_selected(self.chosen)
            .reachable(cx)
            .px(px(14.))
            .py(px(8.))
            .rounded(px(8.))
            .g_text(text::CALLOUT)
            .border_1()
            .border_color(if self.chosen {
                colors.accent
            } else {
                colors.hairline
            })
            .bg(if self.chosen {
                alpha(colors.accent, 0.14)
            } else {
                transparent_black()
            })
            .text_color(colors.text_primary)
            .cursor_pointer()
            .hover_veil_of(colors.row_hover)
            .when_some(self.click, |pill, click| {
                pill.on_click(move |event, window, cx| click(event, window, cx))
            })
            .child(self.label);
        pill.style().refine(&self.style);
        pill
    }
}

#[derive(IntoElement)]
pub struct GOptionRow {
    id: ElementId,
    label: SharedString,
    chosen: bool,
    click: Option<ClickHandler>,
}

impl GOptionRow {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, chosen: bool) -> Self {
        GOptionRow {
            id: id.into(),
            label: label.into(),
            chosen,
            click: None,
        }
    }

    pub fn on_click(
        mut self,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.click = Some(Rc::new(click));
        self
    }
}

impl RenderOnce for GOptionRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        div()
            .id(self.id)
            .role(Role::RadioButton)
            .aria_label(self.label.clone())
            .aria_selected(self.chosen)
            .reachable(cx)
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(12.))
            .py(px(9.))
            .rounded(px(10.))
            .cursor_pointer()
            .hover_veil_of(colors.row_hover)
            .when_some(self.click, |row, click| {
                row.on_click(move |event, window, cx| click(event, window, cx))
            })
            .child(
                div()
                    .flex_1()
                    .g_text(text::BODY)
                    .text_color(colors.text_primary)
                    .child(self.label),
            )
            .when(self.chosen, |row| {
                row.child(icon("check", px(16.), colors.accent))
            })
    }
}
