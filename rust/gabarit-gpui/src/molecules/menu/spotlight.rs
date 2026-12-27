use super::card::GMenu;
use super::host::{HostState, host_closer};
use super::metrics;
use super::state::{Entry, Hosted};
use crate::theme::{ActiveTheme, alpha, black, mix, white};
use gpui::{
    Animation, AnimationExt, AnyElement, App, ElementId, Entity, Hsla, InteractiveElement,
    IntoElement, MouseButton, ParentElement, Pixels, Point, Role, SharedString, Size, Styled,
    Window, anchored, canvas, deferred, div, linear_color_stop, linear_gradient, point, prelude::*,
    px, size,
};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

#[derive(Clone)]
pub struct GSpotlight {
    preview: Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>,
    trailing: bool,
    fade: Option<Hsla>,
    radius: Pixels,
}

impl GSpotlight {
    pub fn new(preview: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
        GSpotlight {
            preview: Rc::new(preview),
            trailing: false,
            fade: None,
            radius: px(14.),
        }
    }

    pub fn trailing(mut self, trailing: bool) -> Self {
        self.trailing = trailing;
        self
    }

    pub fn fade(mut self, color: Hsla) -> Self {
        self.fade = Some(color);
        self
    }
}

pub(super) mod spot {
    pub const MARGIN: f32 = 12.;
    pub const GAP: f32 = 10.;
    pub const MIN_PREVIEW: f32 = 72.;
    pub const FADE: f32 = 64.;
    pub const TRAVEL: f32 = 14.;
    pub const OPEN: u64 = 340;
    pub const CLOSE: u64 = 170;
}

#[derive(Default, Clone, Copy)]
pub(super) struct SpotSizes {
    pill: Option<Size<Pixels>>,
    card: Option<Size<Pixels>>,
}

pub(super) struct Spotlit {
    viewport: Size<Pixels>,
    backdrop: AnyElement,
    preview: AnyElement,
    pill_at: Point<Pixels>,
    card_at: Point<Pixels>,
    sizes: Rc<RefCell<SpotSizes>>,
    closing: bool,
    generation: usize,
}

impl Spotlit {
    pub(super) fn lay(
        self,
        id: ElementId,
        pill: Option<gpui::Div>,
        card: gpui::Div,
    ) -> gpui::Stateful<gpui::Div> {
        let measure = |sizes: Rc<RefCell<SpotSizes>>, is_pill: bool| {
            canvas(
                move |b, _, _| {
                    let mut sizes = sizes.borrow_mut();
                    if is_pill {
                        sizes.pill = Some(b.size);
                    } else {
                        sizes.card = Some(b.size);
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .top(px(0.))
            .left(px(0.))
            .size_full()
        };
        let (generation, closing) = (self.generation, self.closing);
        let piece = |name: &'static str, at: Point<Pixels>, from: f32, element: gpui::Div| {
            spot_animated(
                div().absolute().left(at.x).top(at.y).child(element),
                spot_id(name, generation, closing),
                closing,
                move |this, e| {
                    this.top(at.y + px(from * (1. - e)))
                        .opacity(e.clamp(0., 1.))
                },
            )
        };
        let pill = pill.map(|pill| {
            piece(
                "g-spot-pill",
                self.pill_at,
                spot::TRAVEL,
                pill.child(measure(self.sizes.clone(), true)),
            )
        });
        let card = piece(
            "g-spot-card",
            self.card_at,
            -spot::TRAVEL,
            div()
                .relative()
                .child(card)
                .child(measure(self.sizes.clone(), false)),
        );
        div()
            .id(id)
            .role(Role::Menu)
            .relative()
            .w(self.viewport.width)
            .h(self.viewport.height)
            .child(self.backdrop)
            .child(self.preview)
            .children(pill)
            .child(card)
    }
}

fn spot_id(name: &'static str, generation: usize, closing: bool) -> ElementId {
    ElementId::NamedInteger(
        SharedString::new_static(name),
        generation as u64 * 2 + closing as u64,
    )
}

fn spot_animated(
    element: gpui::Div,
    id: ElementId,
    closing: bool,
    animate: impl Fn(gpui::Div, f32) -> gpui::Div + 'static,
) -> AnyElement {
    if closing {
        element
            .with_animation(
                id,
                Animation::new(Duration::from_millis(spot::CLOSE)).with_easing(gpui::quadratic),
                move |this, t| animate(this, 1. - t),
            )
            .into_any_element()
    } else {
        element
            .with_animation(
                id,
                Animation::new(Duration::from_millis(spot::OPEN)).with_easing(spring_out),
                animate,
            )
            .into_any_element()
    }
}

fn spring_out(t: f32) -> f32 {
    let (c1, u) = (1.1_f32, t - 1.);
    1. + (c1 + 1.) * u * u * u + c1 * u * u
}

fn estimated_height(menu: &GMenu) -> f32 {
    let rows: f32 = menu
        .entries
        .iter()
        .map(|entry| match entry {
            Entry::Item(_) | Entry::Element(_) => metrics::ROW,
            Entry::Separator => 1. + 2. * metrics::SEPARATOR_AIR,
            Entry::Section(_) => metrics::SECTION + 1. + 2. * metrics::SEPARATOR_AIR,
        })
        .sum();
    rows + 2. * metrics::INSET + 2.
}

fn veil(cx: &App) -> (Hsla, Hsla) {
    let colors = cx.theme().colors;
    if cx.theme().is_dark() {
        (alpha(colors.background, 0.74), black(0.32))
    } else {
        (
            alpha(mix(colors.background, white(1.0), 0.30), 0.85),
            black(0.18),
        )
    }
}

pub(super) fn spotlight_overlay(
    state: &Entity<HostState>,
    menu: GMenu,
    spotlight: &GSpotlight,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    let (open, closing, generation, cards, trigger, sizes) = {
        let s = state.read(cx);
        (
            s.open,
            s.closing,
            s.generation,
            s.cards.clone(),
            *s.trigger.borrow(),
            s.spot_sizes.clone(),
        )
    };
    if !open {
        return None;
    }
    let viewport = window.viewport_size();
    let measured = *sizes.borrow();
    let margin = px(spot::MARGIN);
    let gap = px(spot::GAP);
    let pill = if menu.above.is_some() {
        measured.pill.unwrap_or(size(px(300.), px(48.)))
    } else {
        size(px(0.), -gap)
    };
    let card = measured
        .card
        .unwrap_or(size(px(metrics::MIN_WIDTH), px(estimated_height(&menu))));
    let (top, bottom) = (margin, viewport.height - margin);
    let card_room = (bottom - top - pill.height - gap * 2. - px(spot::MIN_PREVIEW)).max(px(120.));
    let card_height = card.height.min(card_room);
    let room = (bottom - top - pill.height - card_height - gap * 2.).max(px(spot::MIN_PREVIEW));
    let height = trigger.size.height.min(room);
    let cut = height < trigger.size.height;
    let total = pill.height + gap + height + gap + card_height;
    let wanted = trigger.origin.y - pill.height - gap;
    let start = wanted.max(top).min((bottom - total).max(top));
    let thing_y = start + pill.height + gap;
    let width = trigger.size.width.min(viewport.width - margin * 2.);
    let side = |w: Pixels| {
        let x = if spotlight.trailing {
            trigger.origin.x + trigger.size.width - w
        } else {
            trigger.origin.x
        };
        x.min(viewport.width - w - margin).max(margin)
    };
    let pill_at = point(side(pill.width), start);
    let card_at = point(side(card.width), thing_y + height + gap);
    let thing_x = side(width);

    let close = host_closer(state);
    let dark = cx.theme().is_dark();
    let (wash, shade) = veil(cx);
    let (left_close, right_close) = (close.clone(), close.clone());
    let backdrop = spot_animated(
        div().absolute().top(px(0.)).left(px(0.)).size_full().child(
            div()
                .id("g-spot-veil")
                .size_full()
                .bg(wash)
                .occlude()
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    left_close(window, cx)
                })
                .on_mouse_down(MouseButton::Right, move |_, window, cx| {
                    right_close(window, cx)
                })
                .on_scroll(|_, _, cx| cx.stop_propagation())
                .child(div().size_full().bg(shade)),
        ),
        spot_id("g-spot-veil", generation, closing),
        closing,
        |this, e| this.opacity(e.clamp(0., 1.)),
    );

    let fade = spotlight.fade.unwrap_or(cx.theme().colors.surface);
    let radius = spotlight.radius;
    let drawn = (spotlight.preview)(window, cx);
    let content = if cut {
        div()
            .relative()
            .size_full()
            .rounded(radius)
            .bg(fade)
            .child(
                div()
                    .absolute()
                    .top(px(0.))
                    .left(px(0.))
                    .w_full()
                    .h(height - radius)
                    .overflow_hidden()
                    .child(div().w_full().flex_none().child(drawn)),
            )
            .child(
                div()
                    .absolute()
                    .left(px(0.))
                    .w_full()
                    .bottom(px(0.))
                    .h(px(spot::FADE) + radius)
                    .rounded_b(radius)
                    .bg(linear_gradient(
                        180.,
                        linear_color_stop(alpha(fade, 0.), 0.),
                        linear_color_stop(fade, 0.8),
                    )),
            )
            .into_any_element()
    } else {
        drawn
    };
    let from_y = trigger.origin.y;
    let thing_close = close.clone();
    let preview = spot_animated(
        div()
            .absolute()
            .left(thing_x)
            .top(thing_y)
            .w(width)
            .h(height)
            .child(
                div()
                    .id("g-spot-thing")
                    .size_full()
                    .rounded(radius)
                    .occlude()
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        thing_close(window, cx)
                    })
                    .child(content),
            ),
        spot_id("g-spot-thing", generation, closing),
        closing,
        move |this, e| {
            let shade = black((if dark { 0.45 } else { 0.20 }) * e.clamp(0., 1.));
            this.top(from_y + (thing_y - from_y) * e)
                .shadow(vec![
                    gpui::BoxShadow::new(px(0.), px(8.), shade).blur_radius(px(24.)),
                ])
                .rounded(radius)
        },
    );

    let mut menu = menu.max_height(card_room).hosted(Hosted {
        close,
        back: None,
        entered: None,
        cards,
        depth: 0,
        focus: None,
    });
    menu.spotlit = Some(Spotlit {
        viewport,
        backdrop,
        preview,
        pill_at,
        card_at,
        sizes,
        closing,
        generation,
    });
    Some(
        deferred(
            anchored().position(point(px(0.), px(0.))).child(
                div()
                    .id(ElementId::NamedInteger(
                        "g-spot-host".into(),
                        generation as u64,
                    ))
                    .child(menu),
            ),
        )
        .with_priority(1)
        .into_any_element(),
    )
}
