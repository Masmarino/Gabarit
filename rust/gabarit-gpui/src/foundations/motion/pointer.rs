use super::spec::SNAPPY;
use gpui::{
    AnimationExt, App, ElementId, Hsla, IntoElement, Pixels, SpringAnimation, Styled, Window,
};
use std::sync::Arc;

pub(crate) fn fade_color<E: Styled + IntoElement + 'static>(
    element: E,
    id: impl Into<ElementId>,
    on: bool,
    from: Hsla,
    to: Hsla,
    paint: impl FnOnce(E, Hsla) -> E + 'static,
) -> gpui::SpringAnimationElement<E> {
    element.with_spring(
        id,
        SpringAnimation::new(SNAPPY).to(on),
        // In sRGB, as `theme::mix`: an HSL blend would turn through other hues.
        move |element, phase| paint(element, crate::theme::mix(from, to, phase.0.clamp(0., 1.))),
    )
}

pub(crate) fn use_hover(
    id: impl Into<ElementId>,
    window: &mut Window,
    cx: &mut App,
) -> (bool, impl Fn(&bool, &mut Window, &mut App) + 'static) {
    let id: ElementId = id.into();
    let state = window.use_keyed_state(
        ElementId::NamedChild(Arc::new(id), "g-hover".into()),
        cx,
        |_, _| false,
    );
    let hovered = *state.read(cx);
    (hovered, move |over: &bool, _: &mut Window, cx: &mut App| {
        let over = *over;
        state.update(cx, |hovered, cx| {
            if *hovered != over {
                *hovered = over;
                cx.notify();
            }
        });
    })
}

pub(crate) fn use_press(
    id: impl Into<ElementId>,
    window: &mut Window,
    cx: &mut App,
) -> (bool, gpui::Entity<bool>) {
    let id: ElementId = id.into();
    let state = window.use_keyed_state(
        ElementId::NamedChild(Arc::new(id), "g-press".into()),
        cx,
        |_, _| false,
    );
    (*state.read(cx), state)
}

pub(crate) fn on_press<E: gpui::InteractiveElement>(element: E, state: &gpui::Entity<bool>) -> E {
    let set = |state: gpui::Entity<bool>, on: bool| {
        move |_: &dyn std::any::Any, cx: &mut App| {
            state.update(cx, |held, cx| {
                if *held != on {
                    *held = on;
                    cx.notify();
                }
            })
        }
    };
    let (down, up, out) = (
        set(state.clone(), true),
        set(state.clone(), false),
        set(state.clone(), false),
    );
    element
        .on_mouse_down(gpui::MouseButton::Left, move |event, _, cx| down(event, cx))
        .on_mouse_up(gpui::MouseButton::Left, move |event, _, cx| up(event, cx))
        .on_mouse_up_out(gpui::MouseButton::Left, move |event, _, cx| out(event, cx))
}

pub(crate) fn fading_layer(
    id: impl Into<ElementId>,
    on: bool,
    color: Hsla,
    radius: Pixels,
) -> gpui::SpringAnimationElement<gpui::Div> {
    gpui::div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .rounded(radius)
        .bg(color)
        .with_spring(id, SpringAnimation::new(SNAPPY).to(on), |layer, phase| {
            layer.opacity(phase.0.clamp(0., 1.))
        })
}
