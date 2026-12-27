use super::card::GMenu;
use super::host::fade_in;
use super::item::GMenuItem;
use super::state::{Hosted, MenuState};
use super::{GMenuBuilder, GMenuClose, metrics};
use gpui::{
    Anchor, AnyElement, App, Bounds, CursorStyle, ElementId, Entity, InteractiveElement,
    IntoElement, ParentElement, Pixels, Styled, Window, anchored, deferred, point, prelude::*, px,
};
use std::rc::Rc;
use std::time::Duration;

pub(super) fn interactive_row(
    row: gpui::Stateful<gpui::Div>,
    index: usize,
    item: &GMenuItem,
    state: Entity<MenuState>,
    hosted: Option<Hosted>,
) -> gpui::Stateful<gpui::Div> {
    let has_submenu = item.submenu.is_some();
    let handler = item.on_click.clone();
    let hover_state = state.clone();
    let click_state = state;
    let close = hosted.as_ref().map(|h| h.close.clone());
    row.cursor(CursorStyle::PointingHand)
        .on_mouse_move(move |_, _, cx| {
            let already = {
                let state = hover_state.read(cx);
                state.pointer && state.lit == Some(index)
            };
            if !already {
                pointer_on(&hover_state, index, has_submenu, cx);
            }
        })
        .on_click(move |event, window, cx| {
            if has_submenu {
                click_state.update(cx, |state, cx| {
                    state.timer = None;
                    state.submenu = Some(index);
                    state.lit = Some(index);
                    state.pointer = true;
                    cx.notify();
                });
                return;
            }
            if let Some(handler) = handler.as_ref() {
                handler(event, window, cx);
            }
            if let Some(close) = close.as_ref() {
                close(window, cx);
            }
        })
}

fn pointer_on(state: &Entity<MenuState>, index: usize, has_submenu: bool, cx: &mut App) {
    let weak = state.downgrade();
    state.update(cx, |state, cx| {
        state.lit = Some(index);
        state.pointer = true;
        let wanted = has_submenu.then_some(index);
        if state.submenu == wanted {
            state.timer = None;
        } else {
            state.timer = Some(cx.spawn(async move |_, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(metrics::SUBMENU_DELAY))
                    .await;
                let _ = weak.update(cx, |state, cx| {
                    if state.lit == Some(index) {
                        state.submenu = wanted;
                        state.submenu_by_keyboard = false;
                        cx.notify();
                    }
                });
            }));
        }
        cx.notify();
    });
}

pub(super) fn open_submenu(
    builder: GMenuBuilder,
    index: usize,
    state: &Entity<MenuState>,
    host: Hosted,
    row: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let (generation, by_keyboard, focus) = {
        let s = state.read(cx);
        (
            s.submenu_generation,
            s.submenu_by_keyboard,
            s.submenu_focus.clone(),
        )
    };
    let back: GMenuClose = {
        let weak = state.downgrade();
        let cards = host.cards.clone();
        let depth = host.depth;
        Rc::new(move |window, cx| {
            cards.borrow_mut().retain(|(d, _)| *d <= depth);
            let _ = weak.update(cx, |state, cx| {
                state.submenu = None;
                window.focus(&state.focus, cx);
                cx.notify();
            });
        })
    };
    let entered: GMenuClose = {
        let weak = state.downgrade();
        Rc::new(move |_, cx| {
            let _ = weak.update(cx, |state, cx| {
                if state.lit != Some(index) || state.timer.is_some() {
                    state.timer = None;
                    state.lit = Some(index);
                    state.pointer = true;
                    cx.notify();
                }
            });
        })
    };
    let menu = builder(host.close.clone(), window, cx);
    let first = menu.reachable().first().copied();
    let menu = GMenu {
        id: ElementId::NamedInteger("g-submenu".into(), (generation << 16 | index) as u64),
        initial: if by_keyboard { first } else { menu.initial },
        ..menu
    }
    .hosted(Hosted {
        close: host.close.clone(),
        back: Some(back),
        entered: Some(entered),
        cards: host.cards.clone(),
        depth: host.depth + 1,
        focus: by_keyboard.then_some(focus),
    });
    deferred(
        anchored()
            .attach(row, Anchor::TopRight)
            .anchor(Anchor::TopLeft)
            .offset(point(px(metrics::INSET + 3.), px(-(metrics::INSET + 1.))))
            .snap_to_window_with_margin(px(metrics::WINDOW_MARGIN))
            .child(fade_in(
                ElementId::NamedInteger("g-submenu-in".into(), generation as u64),
                menu,
            )),
    )
    .with_priority(2 + host.depth)
    .into_any_element()
}
