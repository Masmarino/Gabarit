use super::card::GMenu;
use super::host::{
    GMenuPlacement, host_closer, host_open, host_overlay, host_state, trigger_probe,
};
use super::spotlight::{GSpotlight, spotlight_overlay};
use super::{GMenuBuilder, GMenuClose};
use gpui::{
    AnyElement, App, CursorStyle, ElementId, InteractiveElement, IntoElement, MouseButton,
    ParentElement, RenderOnce, Role, Styled, Window, div, prelude::*,
};
use std::rc::Rc;

#[derive(IntoElement)]
pub struct GContextMenu {
    id: ElementId,
    child: AnyElement,
    menu: GMenuBuilder,
    spotlight: Option<GSpotlight>,
    request: u64,
}

impl GContextMenu {
    pub fn new(
        id: impl Into<ElementId>,
        child: impl IntoElement,
        menu: impl Fn(GMenuClose, &mut Window, &mut App) -> GMenu + 'static,
    ) -> Self {
        GContextMenu {
            id: id.into(),
            child: child.into_any_element(),
            menu: Rc::new(menu),
            spotlight: None,
            request: 0,
        }
    }

    pub fn open_request(mut self, request: u64) -> Self {
        self.request = request;
        self
    }

    pub fn spotlight(mut self, spotlight: GSpotlight) -> Self {
        self.spotlight = Some(spotlight);
        self
    }
}

impl RenderOnce for GContextMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = host_state(self.id.clone(), window, cx);
        if self.request > state.read(cx).request_seen {
            let request = self.request;
            state.update(cx, |state, _| state.request_seen = request);
            host_open(&state, None, window, cx);
        }
        let is_open = state.read(cx).open;
        let overlay = if is_open {
            let menu = (self.menu)(host_closer(&state), window, cx);
            match &self.spotlight {
                Some(spotlight) => spotlight_overlay(&state, menu, spotlight, window, cx),
                None => host_overlay(&state, menu, GMenuPlacement::Below, window, cx),
            }
        } else {
            None
        };
        let spotlit = self.spotlight.is_some();
        let open = state.clone();
        let ctrl_click = state.clone();
        div()
            .id(self.id)
            .when(spotlit, |this| {
                this.relative()
                    .child(trigger_probe(&state, cx))
                    .when(is_open, |this| this.opacity(0.))
            })
            .on_mouse_down(MouseButton::Right, move |event, window, cx| {
                host_open(&open, Some(event.position), window, cx);
                cx.stop_propagation();
            })
            .when(cfg!(target_os = "macos"), |this| {
                this.on_mouse_down(MouseButton::Left, move |event, window, cx| {
                    if event.modifiers.control {
                        host_open(&ctrl_click, Some(event.position), window, cx);
                        cx.stop_propagation();
                    }
                })
            })
            .child(self.child)
            .children(overlay)
    }
}

#[derive(IntoElement)]
pub struct GMenuButton {
    id: ElementId,
    trigger: AnyElement,
    menu: GMenuBuilder,
    placement: GMenuPlacement,
}

impl GMenuButton {
    pub fn new(
        id: impl Into<ElementId>,
        trigger: impl IntoElement,
        menu: impl Fn(GMenuClose, &mut Window, &mut App) -> GMenu + 'static,
    ) -> Self {
        GMenuButton {
            id: id.into(),
            trigger: trigger.into_any_element(),
            menu: Rc::new(menu),
            placement: GMenuPlacement::Below,
        }
    }

    pub fn placement(mut self, placement: GMenuPlacement) -> Self {
        self.placement = placement;
        self
    }
}

impl RenderOnce for GMenuButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = host_state(self.id.clone(), window, cx);
        let is_open = state.read(cx).is_open();
        let overlay = if state.read(cx).open {
            let menu = (self.menu)(host_closer(&state), window, cx);
            host_overlay(&state, menu, self.placement, window, cx)
        } else {
            None
        };
        let toggle = state.clone();
        let close = host_closer(&state);
        div()
            .id(self.id)
            .relative()
            .flex_none()
            .role(Role::Button)
            .aria_expanded(is_open)
            .cursor(CursorStyle::PointingHand)
            .on_click(move |_, window, cx| {
                if toggle.read(cx).is_open() {
                    close(window, cx);
                } else {
                    host_open(&toggle, None, window, cx);
                }
            })
            .child(self.trigger)
            .child(trigger_probe(&state, cx))
            .children(overlay)
    }
}
