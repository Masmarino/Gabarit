use gpui::{App, Global, Pixels, px};

#[derive(Clone, Copy, Default)]
struct PageCorner(Pixels);

impl Global for PageCorner {}

pub fn set_page_corner(radius: Pixels, cx: &mut App) {
    cx.set_global(PageCorner(radius));
}

pub(crate) fn page_corner(cx: &App) -> Pixels {
    cx.try_global::<PageCorner>()
        .map_or(px(0.), |corner| corner.0)
}
