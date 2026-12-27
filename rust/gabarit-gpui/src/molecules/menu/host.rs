use super::card::GMenu;
use super::spotlight::{SpotSizes, spot};
use super::state::{CardBounds, Hosted};
use super::{GMenuClose, metrics};
use gpui::{
    Anchor, Animation, AnimationExt, AnyElement, App, Bounds, ElementId, Entity, FocusHandle,
    InteractiveElement, IntoElement, ParentElement, Pixels, Point, Styled, Task, WeakEntity,
    Window, anchored, canvas, deferred, div, point, px,
};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

pub(super) fn fade_in(id: ElementId, element: impl IntoElement) -> impl IntoElement {
    div().relative().child(element).with_animation(
        id,
        Animation::new(Duration::from_millis(metrics::OPEN)).with_easing(gpui::ease_out_quint()),
        |this, t| this.opacity(t).top(px(-6. * (1. - t))),
    )
}

fn fade_out(id: ElementId, element: impl IntoElement) -> impl IntoElement {
    div().relative().child(element).with_animation(
        id,
        Animation::new(Duration::from_millis(metrics::CLOSE)),
        |this, t| this.opacity(1. - t).top(px(-2. * t)),
    )
}

#[derive(Default)]
pub(crate) struct HostState {
    pub(crate) open: bool,
    pub(super) closing: bool,
    position: Option<Point<Pixels>>,
    pub(super) generation: usize,
    previous_focus: Option<FocusHandle>,
    pub(super) cards: CardBounds,
    pub(super) trigger: Rc<RefCell<Bounds<Pixels>>>,
    timer: Option<Task<()>>,
    pub(super) spot_sizes: Rc<RefCell<SpotSizes>>,
    pub(super) request_seen: u64,
}

impl HostState {
    pub(crate) fn is_open(&self) -> bool {
        self.open && !self.closing
    }
}

pub(crate) fn host_state(id: ElementId, window: &mut Window, cx: &mut App) -> Entity<HostState> {
    window.use_keyed_state(id, cx, |_, _| HostState::default())
}

pub(crate) fn host_open(
    state: &Entity<HostState>,
    position: Option<Point<Pixels>>,
    window: &mut Window,
    cx: &mut App,
) {
    let previous = window.focused(cx);
    state.update(cx, |state, cx| {
        state.open = true;
        state.closing = false;
        state.timer = None;
        state.position = position;
        state.generation += 1;
        state.previous_focus = previous;
        state.cards.borrow_mut().clear();
        cx.notify();
    });
}

pub(crate) fn host_closer(state: &Entity<HostState>) -> GMenuClose {
    let weak: WeakEntity<HostState> = state.downgrade();
    Rc::new(move |window, cx| {
        let weak_timer = weak.clone();
        let _ = weak.update(cx, |state, cx| {
            if !state.open || state.closing {
                return;
            }
            state.closing = true;
            if let Some(previous) = state.previous_focus.take() {
                window.focus(&previous, cx);
            }
            state.timer = Some(cx.spawn(async move |_, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(metrics::CLOSE.max(spot::CLOSE)))
                    .await;
                let _ = weak_timer.update(cx, |state, cx| {
                    state.open = false;
                    state.closing = false;
                    state.cards.borrow_mut().clear();
                    cx.notify();
                });
            }));
            cx.notify();
        });
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum GMenuPlacement {
    #[default]
    Below,
    BelowRight,
    Above,
    AboveRight,
    AboveCenter,
}

pub(crate) fn trigger_probe(state: &Entity<HostState>, cx: &App) -> impl IntoElement {
    let trigger = state.read(cx).trigger.clone();
    canvas(move |b, _, _| *trigger.borrow_mut() = b, |_, _, _, _| {})
        .absolute()
        .top(px(0.))
        .left(px(0.))
        .size_full()
}

pub(crate) fn host_overlay(
    state: &Entity<HostState>,
    menu: GMenu,
    placement: GMenuPlacement,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    let (open, closing, position, generation, cards, trigger) = {
        let s = state.read(cx);
        (
            s.open,
            s.closing,
            s.position,
            s.generation,
            s.cards.clone(),
            *s.trigger.borrow(),
        )
    };
    if !open {
        return None;
    }
    let _ = window;
    let close = host_closer(state);
    let menu = menu.hosted(Hosted {
        close,
        back: None,
        entered: None,
        cards,
        depth: 0,
        focus: None,
    });
    let menu = div()
        .id(ElementId::NamedInteger(
            "g-menu-host".into(),
            generation as u64,
        ))
        .child(menu);
    let animated = if closing {
        fade_out(
            ElementId::NamedInteger("g-menu-out".into(), generation as u64),
            menu,
        )
        .into_any_element()
    } else {
        fade_in(
            ElementId::NamedInteger("g-menu-in".into(), generation as u64),
            menu,
        )
        .into_any_element()
    };
    let gap = px(6.);
    let layer = match position {
        Some(position) => anchored()
            .position(position)
            .snap_to_window_with_margin(px(metrics::WINDOW_MARGIN)),
        None => {
            let (corner, anchor, offset) = match placement {
                GMenuPlacement::Below => (Anchor::BottomLeft, Anchor::TopLeft, point(px(0.), gap)),
                GMenuPlacement::BelowRight => {
                    (Anchor::BottomRight, Anchor::TopRight, point(px(0.), gap))
                }
                GMenuPlacement::Above => (Anchor::TopLeft, Anchor::BottomLeft, point(px(0.), -gap)),
                GMenuPlacement::AboveRight => {
                    (Anchor::TopRight, Anchor::BottomRight, point(px(0.), -gap))
                }
                GMenuPlacement::AboveCenter => {
                    (Anchor::TopCenter, Anchor::BottomCenter, point(px(0.), -gap))
                }
            };
            anchored()
                .attach(trigger, corner)
                .anchor(anchor)
                .offset(offset)
                .snap_to_window_with_margin(px(metrics::WINDOW_MARGIN))
        }
    };
    Some(
        deferred(layer.child(animated))
            .with_priority(1)
            .into_any_element(),
    )
}
