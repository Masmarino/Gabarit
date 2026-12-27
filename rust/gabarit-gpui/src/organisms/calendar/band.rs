use super::OnPick;
use crate::button::ClickHandler;
use crate::hover::GHover;
use crate::keyboard::GReachable;
use crate::theme::{ActiveTheme, GTextExt, alpha};
use crate::tokens::text;
use gpui::{
    App, ClickEvent, ElementId, FontWeight, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, Styled, Window, div, prelude::*, px,
};
use std::rc::Rc;

#[derive(IntoElement)]
pub struct GViewSwitch {
    id: SharedString,
    open: usize,
    views: Vec<SharedString>,
    pick: OnPick,
}

impl GViewSwitch {
    pub fn new(
        id: impl Into<SharedString>,
        open: usize,
        pick: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        GViewSwitch {
            id: id.into(),
            open,
            views: Vec::new(),
            pick: Rc::new(pick),
        }
    }

    pub fn view(mut self, label: impl Into<SharedString>) -> Self {
        self.views.push(label.into());
        self
    }
}

impl RenderOnce for GViewSwitch {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        div()
            .flex()
            .items_center()
            .gap(px(2.))
            .p(px(2.))
            .rounded(px(9.))
            .bg(alpha(colors.text_primary, 0.07))
            .children(self.views.into_iter().enumerate().map(|(rank, label)| {
                let open = rank == self.open;
                let pick = self.pick.clone();
                div()
                    .id(SharedString::from(format!("{}-{label}", self.id)))
                    .role(Role::Tab)
                    .aria_label(label.clone())
                    .aria_selected(open)
                    .reachable(cx)
                    .px(px(12.))
                    .h(px(26.))
                    .flex()
                    .items_center()
                    .rounded(px(7.))
                    .g_text(text::CALLOUT)
                    .map(|view| {
                        if open {
                            view.bg(colors.surface)
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(colors.text_primary)
                        } else {
                            view.text_color(colors.text_secondary)
                                .hover_veil_of(colors.row_hover)
                        }
                    })
                    .cursor_pointer()
                    .on_click(move |_, window, cx| pick(rank, window, cx))
                    .child(label)
            }))
    }
}

#[derive(IntoElement)]
pub struct GBandButton {
    id: ElementId,
    label: SharedString,
    click: ClickHandler,
}

impl GBandButton {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        GBandButton {
            id: id.into(),
            label: label.into(),
            click: Rc::new(click),
        }
    }
}

impl RenderOnce for GBandButton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let click = self.click;
        div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(self.label.clone())
            .reachable(cx)
            .px(px(10.))
            .h(px(28.))
            .flex()
            .items_center()
            .rounded(px(8.))
            .g_text(text::CALLOUT)
            .text_color(colors.text_primary)
            .hover_veil_of(colors.row_hover)
            .cursor_pointer()
            .on_click(move |event, window, cx| click(event, window, cx))
            .child(self.label)
    }
}
