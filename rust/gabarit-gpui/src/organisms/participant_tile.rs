use gpui::{
    Animation, AnimationExt, AnyElement, App, Hsla, ImageSource, IntoElement, ObjectFit,
    ParentElement, RenderOnce, SharedString, Styled, StyledImage, Window, div, img, prelude::*, px,
};

use crate::assets::icon;
use crate::motion;
use crate::overlay_pill::GOverlayPill;
use crate::stage::{self, TILE_RADIUS};

#[derive(IntoElement)]
pub struct GParticipantTile {
    id: SharedString,
    name: SharedString,
    width: f32,
    compact: bool,
    speaking: bool,
    sharing: bool,
    avatar: Option<AnyElement>,
    video: Option<ImageSource>,
    states: Vec<(&'static str, Hsla)>,
    probe: Option<AnyElement>,
}

impl GParticipantTile {
    pub fn new(id: impl Into<SharedString>, name: impl Into<SharedString>, width: f32) -> Self {
        GParticipantTile {
            id: id.into(),
            name: name.into(),
            width,
            compact: false,
            speaking: false,
            sharing: false,
            avatar: None,
            video: None,
            states: Vec::new(),
            probe: None,
        }
    }

    pub fn avatar_size(width: f32, compact: bool) -> f32 {
        if compact {
            34.
        } else {
            (width * 0.3).clamp(40., 96.)
        }
    }

    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    pub fn speaking(mut self, speaking: bool) -> Self {
        self.speaking = speaking;
        self
    }

    pub fn sharing(mut self, sharing: bool) -> Self {
        self.sharing = sharing;
        self
    }

    pub fn avatar(mut self, avatar: impl IntoElement) -> Self {
        self.avatar = Some(avatar.into_any_element());
        self
    }

    pub fn video(mut self, video: Option<impl Into<ImageSource>>) -> Self {
        self.video = video.map(Into::into);
        self
    }

    pub fn state(mut self, shown: bool, icon: &'static str, color: impl Into<Hsla>) -> Self {
        if shown {
            self.states.push((icon, color.into()));
        }
        self
    }

    pub fn probe(mut self, probe: impl IntoElement) -> Self {
        self.probe = Some(probe.into_any_element());
        self
    }
}

fn speaking_edge(id: SharedString, cx: &App) -> AnyElement {
    let edge = stage::rim(cx).border_3().border_color(stage::live());
    if motion::reduced(cx) {
        return edge.into_any_element();
    }
    edge.with_animation(id, Animation::new(motion::QUICK), |edge, t| {
        edge.opacity(motion::ease_out(t))
    })
    .into_any_element()
}

impl RenderOnce for GParticipantTile {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let margin = if self.compact { 4. } else { 8. };
        let mut pill = GOverlayPill::new(self.name).compact(self.compact);
        for (name, color) in self.states {
            pill = pill.icon(name, color);
        }
        div()
            .relative()
            .rounded(px(TILE_RADIUS))
            .overflow_hidden()
            .bg(stage::raised())
            .map(|tile| {
                if self.compact {
                    tile.w(px(self.width)).h(px(self.width * 0.75))
                } else {
                    tile.size_full()
                }
            })
            .map(|tile| match self.video {
                Some(video) => tile.child(
                    img(video)
                        .absolute()
                        .inset_0()
                        .size_full()
                        .rounded(px(TILE_RADIUS))
                        .object_fit(ObjectFit::Cover),
                ),
                None => tile.child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .children(self.avatar),
                ),
            })
            .children(self.probe)
            .when(self.sharing, |tile| {
                tile.child(
                    div()
                        .absolute()
                        .top(px(margin))
                        .right(px(margin))
                        .p(px(5.))
                        .rounded_full()
                        .bg(stage::veil(0.75))
                        .child(icon("monitor", px(11.), stage::ink())),
                )
            })
            .child(
                div()
                    .absolute()
                    .left(px(margin))
                    .bottom(px(margin))
                    .max_w(px(self.width - 2. * margin))
                    .child(pill),
            )
            .child(if self.speaking {
                speaking_edge(self.id, cx)
            } else {
                stage::rim(cx).into_any_element()
            })
    }
}
