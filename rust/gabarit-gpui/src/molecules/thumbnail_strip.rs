use std::rc::Rc;

use gpui::{
    App, IntoElement, ParentElement, RenderOnce, ScrollHandle, SharedString, Styled, Window, div,
    prelude::*, px,
};

use crate::media_tile::GMediaTile;
use crate::press;
use crate::theme::white;

const SIDE: f32 = 56.;
const RADIUS: f32 = 10.;

type Choose = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// The pictures of a set, small, under the one shown large.
#[derive(IntoElement)]
pub struct GThumbnailStrip {
    id: SharedString,
    current: usize,
    title: fn(usize, usize) -> String,
    scroll: Option<ScrollHandle>,
    pictures: Vec<GMediaTile>,
    choose: Option<Choose>,
}

impl GThumbnailStrip {
    pub fn new(
        id: impl Into<SharedString>,
        current: usize,
        title: fn(usize, usize) -> String,
    ) -> Self {
        GThumbnailStrip {
            id: id.into(),
            current,
            title,
            scroll: None,
            pictures: Vec::new(),
            choose: None,
        }
    }

    pub fn pictures(mut self, pictures: impl IntoIterator<Item = GMediaTile>) -> Self {
        self.pictures.extend(pictures);
        self
    }

    /// The caller calls `scroll_to_item` when the current picture changes.
    pub fn track_scroll(mut self, scroll: &ScrollHandle) -> Self {
        self.scroll = Some(scroll.clone());
        self
    }

    pub fn on_choose(mut self, choose: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.choose = Some(Rc::new(choose));
        self
    }
}

impl RenderOnce for GThumbnailStrip {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let count = self.pictures.len();
        let (id, current, title, choose) = (self.id, self.current, self.title, self.choose);
        let pictures = self
            .pictures
            .into_iter()
            .enumerate()
            .map(|(index, picture)| {
                let choose = choose.clone();
                press::still(
                    SharedString::from(format!("{id}-{index}")),
                    title(index + 1, count),
                    cx,
                )
                .aria_selected(index == current)
                .relative()
                .flex_none()
                .rounded(px(RADIUS))
                .when(index != current, |tile| {
                    tile.opacity(0.5).hover(|tile| tile.opacity(0.85))
                })
                .child(picture.sized(SIDE, SIDE).radius(RADIUS))
                .when(index == current, |tile| {
                    tile.child(
                        div()
                            .absolute()
                            .inset_0()
                            .rounded(px(RADIUS))
                            .border_2()
                            .border_color(white(0.95)),
                    )
                })
                .when_some(choose, |tile, choose| {
                    tile.cursor_pointer()
                        .on_click(move |_, window, cx| choose(index, window, cx))
                })
            })
            .collect::<Vec<_>>();
        div().w_full().flex().justify_center().child(
            div()
                .id(id.clone())
                .max_w_full()
                .flex()
                .gap(px(8.))
                .overflow_x_scroll()
                .restrict_scroll_to_axis()
                .when_some(self.scroll, |strip, scroll| strip.track_scroll(&scroll))
                .children(pictures),
        )
    }
}
