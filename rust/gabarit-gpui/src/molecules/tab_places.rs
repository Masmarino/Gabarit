use std::sync::Arc;

use gpui::{App, Bounds, ElementId, Entity, Pixels, SharedString, Window};

/// Where each tab lies from the first box measured, and how wide it is, kept from one frame to the next.
pub(super) type TabPlaces = Entity<Vec<(f32, f32)>>;

pub(super) fn use_tab_places(
    id: &ElementId,
    name: &'static str,
    window: &mut Window,
    cx: &mut App,
) -> TabPlaces {
    let id = ElementId::NamedChild(Arc::new(id.clone()), SharedString::new_static(name));
    window.use_keyed_state(id, cx, |_, _| Vec::new())
}

pub(super) fn keep_places(
    places: &TabPlaces,
    bounds: &[Bounds<Pixels>],
    skip: usize,
    count: usize,
    cx: &mut App,
) {
    let Some(first) = bounds.first() else { return };
    let measured: Vec<(f32, f32)> = bounds
        .iter()
        .skip(skip)
        .take(count)
        .map(|b| ((b.left() - first.left()).as_f32(), b.size.width.as_f32()))
        .collect();
    if *places.read(cx) != measured {
        places.update(cx, |places, cx| {
            *places = measured;
            cx.notify();
        });
    }
}
