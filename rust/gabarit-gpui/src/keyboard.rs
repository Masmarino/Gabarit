//! Reaching an element with the keyboard (5.2). GPUI binds no Tab: [`tab_navigation`] does, and
//! [`GReachable::reachable`] makes an element reachable, with the focus ring. For a screen reader an element needs an
//! identifier **and** a role; its name is its `aria_label`.

use gpui::{
    App, BoxShadow, Div, FocusHandle, Hsla, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, StatefulInteractiveElement, Styled, Window, div, point, prelude::*, px,
};

use crate::theme::{ActiveTheme, alpha, hsla};
use crate::tokens::palette;

/// The focus ring: a 2-point line inside the element (an inner shadow): nothing moves around it, and a scrolling list
/// does not clip it.
pub fn focus_ring(cx: &App) -> Vec<BoxShadow> {
    focus_ring_of(cx.theme().colors.accent)
}

/// The ring of a given accent.
pub fn focus_ring_of(accent: Hsla) -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: alpha(accent, 0.8),
        offset: point(px(0.), px(0.)),
        blur_radius: px(0.),
        spread_radius: px(2.),
        inset: true,
    }]
}

/// The ring on what stays dark whatever the theme (a call, the full screen): Gabarit's dark accent.
pub fn focus_ring_on_dark() -> Vec<BoxShadow> {
    focus_ring_of(hsla(palette::RUST_400))
}

pub trait GReachable: StatefulInteractiveElement + Sized {
    /// Reached by Tab, triggered by Enter and Space (its `on_click`), the focus ring when the keyboard reached it.
    fn reachable(self, cx: &App) -> Self {
        self.reachable_with(focus_ring(cx))
    }

    /// [`Self::reachable`], the ring already taken (in a closure without the context, or on a dark ground).
    fn reachable_with(self, ring: Vec<BoxShadow>) -> Self {
        self.focusable()
            .tab_stop(true)
            .focus_visible(move |style| style.shadow(ring))
    }
}

impl<E: StatefulInteractiveElement> GReachable for E {}

/// Tab and Shift + Tab in a window: the next reachable element, or the previous one. Laid on the window's root (its
/// focus); what takes Tab for itself stops the key before.
pub fn tab_navigation<E: InteractiveElement>(element: E) -> E {
    element.on_key_down(|event: &KeyDownEvent, window, cx| {
        let key = &event.keystroke;
        let modifiers = key.modifiers;
        if key.key != "tab" || modifiers.control || modifiers.alt || modifiers.platform {
            return;
        }
        if modifiers.shift {
            window.focus_prev(cx);
        } else {
            window.focus_next(cx);
        }
        cx.stop_propagation();
    })
}

/// The ring around a component that takes the focus without drawing one (`GRailItem`): `handle`, kept by the view,
/// holds the component; the ring shows when the focus is in it and the keyboard put it there.
pub fn focus_ring_around(
    handle: &FocusHandle,
    radius: f32,
    child: impl IntoElement,
    window: &Window,
    cx: &App,
) -> Div {
    let visible = handle.contains_focused(window, cx) && window.last_input_was_keyboard();
    let color = alpha(cx.theme().colors.accent, 0.8);
    div()
        .relative()
        .track_focus(handle)
        .child(child)
        .when(visible, |this| {
            this.child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .rounded(px(radius))
                    .border_2()
                    .border_color(color),
            )
        })
}
