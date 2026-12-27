use gpui::{
    App, Hsla, IntoElement, PathBuilder, Pixels, RenderOnce, Styled, Window, canvas, point, px,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GSide {
    Top,
    Bottom,
    Left,
    Right,
}

impl GSide {
    pub fn is_across(self) -> bool {
        matches!(self, GSide::Left | GSide::Right)
    }
}

#[derive(IntoElement)]
pub struct GTip {
    side: GSide,
    end: (Pixels, Pixels),
    length: Pixels,
    foot: Pixels,
    color: Option<Hsla>,
    opacity: f32,
}

impl GTip {
    pub fn new(side: GSide, x: impl Into<Pixels>, y: impl Into<Pixels>) -> Self {
        GTip {
            side,
            end: (x.into(), y.into()),
            length: px(8.),
            foot: px(16.),
            color: None,
            opacity: 1.,
        }
    }

    pub fn size(mut self, length: impl Into<Pixels>, foot: impl Into<Pixels>) -> Self {
        self.length = length.into();
        self.foot = foot.into();
        self
    }

    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    pub fn opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity;
        self
    }
}

impl RenderOnce for GTip {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self.color.unwrap_or_else(|| crate::glass::thick_ground(cx));
        let ((x, y), length, half) = (self.end, self.length, self.foot / 2.);
        let feet = match self.side {
            GSide::Top => [(-half, length), (half, length)],
            GSide::Bottom => [(-half, -length), (half, -length)],
            GSide::Left => [(length, -half), (length, half)],
            GSide::Right => [(-length, -half), (-length, half)],
        };
        canvas(
            |_, _, _| {},
            move |bounds, _, window, _| {
                let end = point(bounds.origin.x + x, bounds.origin.y + y);
                let mut path = PathBuilder::fill();
                path.move_to(point(end.x + feet[0].0, end.y + feet[0].1));
                path.line_to(end);
                path.line_to(point(end.x + feet[1].0, end.y + feet[1].1));
                path.close();
                if let Ok(path) = path.build() {
                    window.paint_path(path, color);
                }
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .opacity(self.opacity)
    }
}
