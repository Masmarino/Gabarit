//! The round avatar: a person's picture, or their initials on a ground of their own colour, with the unread count, the
//! presence, a ring (a story, a rank) or a rim (an avatar laid on another).

use gpui::{
    App, ElementId, Hsla, ImageSource, IntoElement, ObjectFit, ParentElement, RenderOnce, Role,
    SharedString, Styled, StyledImage, Window, div, img, linear_color_stop, linear_gradient,
    prelude::*, px,
};

use crate::feedback::GUnreadBadge;
use crate::motion::{GMotion, GMotionExt};
use crate::theme::{ActiveTheme, GTextExt, black, family, hsla, mix, white};
use crate::tokens::{palette, text};

/// A person's grounds: the palette's deep tones, each person always the same.
const GROUNDS: [crate::tokens::GRgba; 6] = [
    palette::RUST_500,
    palette::PATINA_600,
    palette::INDIGO_600,
    palette::AMBER_600,
    palette::RED_600,
    palette::SLATE_600,
];

/// A person's presence (5.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GPresence {
    /// Green.
    Online,
    /// Yellow, a moon.
    Away,
    /// Red, barred.
    Busy,
    /// Grey, hollow.
    Offline,
}

impl GPresence {
    pub fn color(self, cx: &App) -> Hsla {
        let colors = &cx.theme().colors;
        match self {
            GPresence::Online => colors.success,
            GPresence::Away => colors.warning,
            GPresence::Busy => colors.error,
            GPresence::Offline => colors.text_discret,
        }
    }
}

/// The dot of a presence, `size` points, on `ground` (its rim): it pops when the presence changes. `key`: whose it is.
pub fn presence_dot(
    key: &str,
    presence: GPresence,
    size: f32,
    ground: Hsla,
    cx: &App,
) -> gpui::AnyElement {
    let hole = || div().rounded_full().bg(ground);
    let inside = match presence {
        GPresence::Busy => Some(hole().w(px(size * 0.5)).h(px((size * 0.16).max(1.5)))),
        GPresence::Offline => Some(hole().size(px(size * 0.36))),
        GPresence::Away => Some(
            hole()
                .absolute()
                .top(px(-size * 0.08))
                .left(px(-size * 0.08))
                .size(px(size * 0.55)),
        ),
        GPresence::Online => None,
    };
    div()
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .size(px(size))
        .rounded_full()
        .bg(presence.color(cx))
        .border_2()
        .border_color(ground)
        .children(inside)
        .g_enter(
            SharedString::from(format!("g-presence-{key}-{presence:?}")),
            GMotion::pop(),
            cx,
        )
        .into_any_element()
}

/// Two avatars, the second laid on the first (a group), in a square of `size`; each is [`pair_size`] wide.
pub fn pair(first: impl IntoElement, second: impl IntoElement, size: f32) -> gpui::Div {
    let at = |left: f32| div().absolute().top(px(size * 0.17)).left(px(size * left));
    div()
        .relative()
        .flex_none()
        .size(px(size))
        .child(at(-0.12).child(first))
        .child(at(0.42).child(second))
}

/// The size of each avatar of a [`pair`].
pub fn pair_size(size: f32) -> f32 {
    size * 0.66
}

#[derive(IntoElement)]
pub struct GAvatar {
    name: SharedString,
    size: f32,
    unread: usize,
    presence: Option<GPresence>,
    ground: Option<Hsla>,
    color: Option<Hsla>,
    initials: Option<SharedString>,
    picture: Option<ImageSource>,
    ring: Option<Hsla>,
    rim: Option<(Hsla, f32)>,
}

impl GAvatar {
    pub fn new(name: impl Into<SharedString>) -> Self {
        GAvatar {
            name: name.into(),
            size: 32.,
            unread: 0,
            presence: None,
            ground: None,
            color: None,
            initials: None,
            picture: None,
            ring: None,
            rim: None,
        }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// The unread count, on the top right corner.
    pub fn unread(mut self, count: usize) -> Self {
        self.unread = count;
        self
    }

    /// A green dot on the bottom right corner.
    pub fn online(self, online: bool) -> Self {
        self.presence(online.then_some(GPresence::Online))
    }

    /// The presence's dot, on the bottom right corner (5.2).
    pub fn presence(mut self, presence: Option<GPresence>) -> Self {
        self.presence = presence;
        self
    }

    /// The colour behind the avatar, for the presence's rim (the surface by default).
    pub fn ground(mut self, ground: Hsla) -> Self {
        self.ground = Some(ground);
        self
    }

    /// Their own colour, lit from the top (5.2); by default, one of Gabarit's, from the name.
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }

    /// Their initials, when the app makes them itself.
    pub fn initials(mut self, initials: impl Into<SharedString>) -> Self {
        self.initials = Some(initials.into());
        self
    }

    /// Their picture (5.2), over the whole disc; [`Self::picture_size`] says at what size to decode it.
    pub fn picture(mut self, picture: impl Into<ImageSource>) -> Self {
        self.picture = Some(picture.into());
        self
    }

    /// A ring around it, 2 points away (a story to see).
    pub fn ring(mut self, color: Hsla) -> Self {
        self.ring = Some(color);
        self
    }

    /// A rim on the edge of the disc (an avatar laid on another).
    pub fn rim(mut self, color: Hsla, width: f32) -> Self {
        self.rim = Some((color, width));
        self
    }

    /// The side of the picture inside the rim, in points.
    pub fn picture_size(&self) -> f32 {
        self.size - 2. * self.rim.map_or(0., |(_, width)| width)
    }
}

/// "Marie Curie" → "MC"; "florian" → "F".
pub fn initials(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|word| word.chars().next())
        .take(2)
        .flat_map(char::to_uppercase)
        .collect()
}

impl RenderOnce for GAvatar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let side = self.picture_size();
        let hash = self
            .name
            .bytes()
            .fold(5381u32, |hash, byte| hash.wrapping_mul(33) ^ byte as u32);
        let color = self.color.unwrap_or_else(|| {
            let color = hsla(GROUNDS[hash as usize % GROUNDS.len()]);
            // A little lighter in dark, so that it does not sink into the page.
            if cx.theme().is_dark() {
                mix(color, white(1.), 0.12)
            } else {
                color
            }
        });
        let letters = self.initials.unwrap_or_else(|| initials(&self.name).into());
        let scale = if letters.chars().count() > 1 {
            0.38
        } else {
            0.42
        };
        let disc = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(self.size))
            .rounded_full()
            .bg(linear_gradient(
                180.0,
                linear_color_stop(mix(color, white(1.), 0.18), 0.0),
                linear_color_stop(mix(color, black(1.), 0.08), 1.0),
            ))
            .when_some(self.rim, |this, (color, width)| {
                this.border(px(width)).border_color(color)
            })
            .text_color(white(1.))
            .g_text(text::HEADLINE)
            .font_family(family(crate::tokens::GFamily::Text))
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .text_size(px(self.size * scale))
            .line_height(px(self.size))
            // Letters only without a picture: under one, they showed through as soon as a row was dimmed (GPUI dims
            // each layer).
            .map(|this| match self.picture {
                None => this.child(gpui::Text::new_inaccessible(letters)),
                Some(picture) => this.child(
                    img(picture)
                        .absolute()
                        .top_0()
                        .left_0()
                        .size(px(side))
                        .rounded_full()
                        .object_fit(ObjectFit::Cover),
                ),
            });
        let ground = self.ground.unwrap_or(cx.theme().colors.surface);
        let dot = self.presence.map(|presence| {
            div()
                .absolute()
                .bottom(px(-1.))
                .right(px(-1.))
                .child(presence_dot(
                    &self.name,
                    presence,
                    (self.size * 0.34).max(11.),
                    ground,
                    cx,
                ))
        });
        div()
            .id(ElementId::from(SharedString::from(format!(
                "g-avatar-{}",
                self.name
            ))))
            .role(Role::Image)
            .aria_label(self.name)
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .map(|this| match self.ring {
                Some(ring) => this
                    .size(px(self.size + 8.))
                    .rounded_full()
                    .border_2()
                    .border_color(ring),
                None => this.size(px(self.size)),
            })
            .child(disc)
            .children(dot)
            .when(self.unread > 0, |this| {
                this.child(
                    div()
                        .absolute()
                        .top(px(-4.))
                        .right(px(-6.))
                        .child(GUnreadBadge::new(self.unread)),
                )
            })
    }
}
