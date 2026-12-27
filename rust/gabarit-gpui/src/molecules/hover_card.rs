use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyElement, App, Bounds, IntoElement, ParentElement, Pixels,
    RenderOnce, SharedString, Styled, Window, anchored, deferred, div, point, px,
};

use crate::atoms::tip::{GSide, GTip};
use crate::glass::{self, GGlassDensity, GMaterial};
use crate::motion;
use crate::tokens::radius;

const EDGE: f32 = 8.;
const CORNER: f32 = 14.;
const TIP: f32 = 7.;

#[derive(IntoElement)]
pub struct GHoverCard {
    id: SharedString,
    over: Bounds<Pixels>,
    top: Option<Pixels>,
    width: f32,
    priority: usize,
    children: Vec<AnyElement>,
}

impl GHoverCard {
    pub fn new(id: impl Into<SharedString>, over: Bounds<Pixels>) -> Self {
        GHoverCard {
            id: id.into(),
            over,
            top: None,
            width: 248.,
            priority: 3,
            children: Vec::new(),
        }
    }

    pub fn top(mut self, top: impl Into<Pixels>) -> Self {
        self.top = Some(top.into());
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn priority(mut self, priority: usize) -> Self {
        self.priority = priority;
        self
    }

    fn place(center: f32, width: f32, window: f32) -> (f32, f32) {
        let left = (center - width / 2.).clamp(EDGE, (window - width - EDGE).max(EDGE));
        let tip = (center - left - TIP).clamp(CORNER, width - CORNER - 2. * TIP) + TIP;
        (left, tip)
    }
}

impl ParentElement for GHoverCard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for GHoverCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let view = window.viewport_size().width;
        let (left, tip) = Self::place(f32::from(self.over.center().x), self.width, f32::from(view));
        let top = self.top.unwrap_or(self.over.bottom() + px(EDGE));
        let card = glass::panel(GMaterial::content(GGlassDensity::Thick), radius::XXL, cx)
            .w(px(self.width))
            .px(px(14.))
            .py(px(12.))
            .child(GTip::new(GSide::Top, px(tip), px(-TIP)).size(px(TIP), px(2. * TIP)))
            .children(self.children);
        let place = SharedString::from(format!("{}-place", self.id));
        let card = div().child(card).with_animation(
            self.id,
            Animation::new(Duration::from_millis(80)),
            Styled::opacity,
        );
        let card = motion::spring_to(
            div().child(card),
            place,
            motion::SPRING,
            left,
            cx,
            |e, x| e.ml(px(x)),
        );
        deferred(
            anchored()
                .position(point(px(0.), top))
                .child(div().w(view).child(card)),
        )
        .with_priority(self.priority)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_stays_in_the_window_its_point_on_the_thing() {
        assert_eq!(GHoverCard::place(500., 248., 1000.), (376., 124.));
        assert_eq!(GHoverCard::place(40., 248., 1000.), (8., 32.));
        assert_eq!(GHoverCard::place(990., 248., 1000.), (744., 227.));
    }
}
