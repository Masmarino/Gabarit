use crate::button::ClickHandler;
use crate::hover::GHover;
use crate::keyboard::GReachable;
use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::text;
use gpui::{
    AnyElement, App, ClickEvent, ElementId, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, Styled, Window, div, prelude::*, px, transparent_black,
};
use std::rc::Rc;

#[derive(IntoElement)]
pub struct GOptionTile {
    id: ElementId,
    title: SharedString,
    chosen: bool,
    drawing: AnyElement,
    locked: Option<SharedString>,
    click: Option<ClickHandler>,
}

impl GOptionTile {
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        chosen: bool,
        drawing: impl IntoElement,
    ) -> Self {
        GOptionTile {
            id: id.into(),
            title: title.into(),
            chosen,
            drawing: drawing.into_any_element(),
            locked: None,
            click: None,
        }
    }

    pub fn locked(mut self, locked: Option<impl Into<SharedString>>) -> Self {
        self.locked = locked.map(Into::into);
        self
    }

    pub fn on_click(
        mut self,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.click = Some(Rc::new(click));
        self
    }
}

impl RenderOnce for GOptionTile {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let open = self.locked.is_none();
        div()
            .id(self.id)
            .role(Role::RadioButton)
            .aria_label(self.title.clone())
            .aria_selected(self.chosen)
            .w(px(112.))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(6.))
            .p(px(6.))
            .rounded(px(14.))
            .border_2()
            .border_color(if self.chosen {
                colors.accent
            } else {
                transparent_black()
            })
            .map(|tile| {
                if open {
                    tile.reachable(cx)
                        .cursor_pointer()
                        .hover_veil_of(colors.row_hover)
                } else {
                    tile.opacity(0.5)
                }
            })
            .when_some(self.click.filter(|_| open), |tile, click| {
                tile.on_click(move |event, window, cx| click(event, window, cx))
            })
            .child(self.drawing)
            .child(
                div()
                    .g_text(text::CAPTION)
                    .text_color(colors.text_primary)
                    .text_center()
                    .line_clamp(2)
                    .child(self.title),
            )
            .children(self.locked.map(|locked| {
                div()
                    .g_text(text::CAPTION_2)
                    .text_color(colors.text_secondary)
                    .child(locked)
            }))
    }
}

#[derive(IntoElement)]
pub struct GOptionDisc {
    id: ElementId,
    label: SharedString,
    chosen: bool,
    disc: AnyElement,
    click: Option<ClickHandler>,
}

impl GOptionDisc {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        chosen: bool,
        disc: impl IntoElement,
    ) -> Self {
        GOptionDisc {
            id: id.into(),
            label: label.into(),
            chosen,
            disc: disc.into_any_element(),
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

impl RenderOnce for GOptionDisc {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let accent = cx.theme().colors.accent;
        div()
            .id(self.id)
            .role(Role::RadioButton)
            .aria_label(self.label)
            .aria_selected(self.chosen)
            .reachable(cx)
            .p(px(3.))
            .rounded_full()
            .border_2()
            .border_color(if self.chosen {
                accent
            } else {
                transparent_black()
            })
            .cursor_pointer()
            .hover_dim()
            .when_some(self.click, |disc, click| {
                disc.on_click(move |event, window, cx| click(event, window, cx))
            })
            .child(self.disc)
    }
}
