use std::rc::Rc;

use gpui::{
    App, BoxShadow, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div,
    prelude::*, px,
};

use crate::badge::GUnreadBadge;
use crate::button::ClickHandler;
use crate::dot::GDot;
use crate::media_button::GMediaButton;
use crate::media_tile::GMediaTile;
use crate::press;
use crate::theme::{ActiveTheme, alpha, black};

const BEHIND: usize = 3;
const ASIDE: f32 = 9.;
const DOWN: f32 = 3.;
const DOTS: usize = 12;

type Turn = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// The words read aloud or shown on hover: to open, the previous picture, the next one.
#[derive(Clone)]
pub struct GPhotoStackLabels {
    pub open: SharedString,
    pub previous: SharedString,
    pub next: SharedString,
}

/// Pictures sent together: the one on top, the next ones behind it. `mirrored`: fanned out to the left (one's own message).
#[derive(IntoElement)]
pub struct GPhotoStack {
    id: SharedString,
    index: usize,
    size: (f32, f32),
    radius: f32,
    mirrored: bool,
    labels: GPhotoStackLabels,
    pictures: Vec<GMediaTile>,
    open: Option<ClickHandler>,
    turn: Option<Turn>,
}

impl GPhotoStack {
    pub fn new(
        id: impl Into<SharedString>,
        index: usize,
        width: f32,
        height: f32,
        labels: GPhotoStackLabels,
    ) -> Self {
        GPhotoStack {
            id: id.into(),
            index,
            size: (width, height),
            radius: 14.,
            mirrored: false,
            labels,
            pictures: Vec::new(),
            open: None,
            turn: None,
        }
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    pub fn mirrored(mut self, mirrored: bool) -> Self {
        self.mirrored = mirrored;
        self
    }

    /// Every picture, in the order they were sent.
    pub fn pictures(mut self, pictures: impl IntoIterator<Item = GMediaTile>) -> Self {
        self.pictures.extend(pictures);
        self
    }

    pub fn on_open(
        mut self,
        open: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.open = Some(Rc::new(open));
        self
    }

    pub fn on_turn(mut self, turn: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.turn = Some(Rc::new(turn));
        self
    }
}

impl RenderOnce for GPhotoStack {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let count = self.pictures.len().max(1);
        let index = self.index % count;
        let behind = BEHIND.min(count - 1);
        let (width, height) = self.size;
        let (aside, down) = (ASIDE * behind as f32, DOWN * behind as f32);
        let group = SharedString::from(format!("{}-stack", self.id));
        let mut cards: Vec<(usize, GMediaTile)> = self
            .pictures
            .into_iter()
            .enumerate()
            .map(|(position, picture)| ((position + count - index) % count, picture))
            .filter(|(rank, _)| *rank <= behind)
            .collect();
        cards.sort_by_key(|(rank, _)| std::cmp::Reverse(*rank));
        let cards = cards.into_iter().map(|(rank, picture)| {
            let depth = rank as f32;
            let scale = 1. - 0.04 * depth;
            let (w, h) = (width * scale, height * scale);
            let shift = if self.mirrored {
                aside - ASIDE * depth
            } else {
                ASIDE * depth
            };
            div()
                .absolute()
                .left(px(shift + (width - w) / 2.))
                .top(px(DOWN * depth * 2. + (height - h) / 2.))
                .rounded(px(self.radius))
                .shadow(vec![
                    BoxShadow::new(px(0.), px(2.), black(0.16)).blur_radius(px(6.)),
                ])
                .child(picture.sized(w, h).radius(self.radius))
                .when(rank > 0, |card| {
                    card.child(
                        div()
                            .absolute()
                            .inset_0()
                            .rounded(px(self.radius))
                            .bg(black(0.06 * depth)),
                    )
                })
        });
        let turn = self.turn.filter(|_| count > 1);
        let left = if self.mirrored { aside } else { 0. };
        let arrow = |name: &'static str, icon: &'static str, label: SharedString, to: usize| {
            let turn = turn.clone();
            div()
                .absolute()
                .top(px(height / 2. - 15.))
                .invisible()
                .cursor_pointer()
                .group_hover(group.clone(), |arrow| arrow.visible())
                .child(
                    GMediaButton::new(
                        SharedString::from(format!("{}-{name}", self.id)),
                        icon,
                        label,
                    )
                    .size(30., 14.)
                    .radius(15.)
                    .colors(black(0.5), gpui::white())
                    .on_click(move |_, window, cx| {
                        cx.stop_propagation();
                        if let Some(turn) = &turn {
                            turn(to, window, cx);
                        }
                    }),
                )
        };
        let previous = arrow(
            "previous",
            "caret-left",
            self.labels.previous,
            (index + count - 1) % count,
        )
        .left(px(left + 8.));
        let next = arrow("next", "caret-right", self.labels.next, (index + 1) % count)
            .left(px(left + width - 38.));
        let turns = turn.is_some();
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(
                press::still(self.id.clone(), self.labels.open, cx)
                    .group(group)
                    .relative()
                    .w(px(width + aside))
                    .h(px(height + down * 2.))
                    .children(cards)
                    .when(count > 1, |stack| {
                        stack.child(
                            div()
                                .absolute()
                                .left(px(left + width - 30.))
                                .top(px(height - 26.))
                                .child(GUnreadBadge::new(count).color(black(0.62), gpui::white())),
                        )
                    })
                    .when(turns, |stack| stack.child(previous).child(next))
                    .when_some(self.open, |stack, open| {
                        stack
                            .cursor_pointer()
                            .on_click(move |event, window, cx| open(event, window, cx))
                    }),
            )
            .when((2..=DOTS).contains(&count), |stack| {
                stack.child(
                    div()
                        .w(px(width))
                        .ml(px(left))
                        .flex()
                        .justify_center()
                        .gap(px(5.))
                        .children((0..count).map(|dot| {
                            GDot::new().size(5.).color(if dot == index {
                                colors.text_primary
                            } else {
                                alpha(colors.text_discret, 0.4)
                            })
                        })),
                )
            })
    }
}
