use gpui::{
    App, FontWeight, Hsla, ImageSource, IntoElement, ObjectFit, RenderOnce, SharedString, Styled,
    StyledImage as _, Window, div, img, prelude::*, px,
};

#[derive(IntoElement)]
pub struct GLogoTile {
    initials: SharedString,
    color: Hsla,
    picture: Option<ImageSource>,
    size: f32,
    radius: f32,
}

impl GLogoTile {
    pub fn new(initials: impl Into<SharedString>, color: impl Into<Hsla>) -> Self {
        GLogoTile {
            initials: initials.into(),
            color: color.into(),
            picture: None,
            size: 30.,
            radius: 10.,
        }
    }

    pub fn picture(mut self, picture: Option<impl Into<ImageSource>>) -> Self {
        self.picture = picture.map(Into::into);
        self
    }

    pub fn size(mut self, size: f32, radius: f32) -> Self {
        self.size = size;
        self.radius = radius;
        self
    }
}

impl RenderOnce for GLogoTile {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let (size, radius) = (px(self.size), px(self.radius));
        div()
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(size)
            .rounded(radius)
            .bg(self.color)
            .text_size(px(self.size * 0.44))
            .font_weight(FontWeight::BOLD)
            .text_color(gpui::white())
            .when(self.picture.is_none(), |tile| tile.child(self.initials))
            .children(self.picture.map(|picture| {
                img(picture)
                    .absolute()
                    .top_0()
                    .left_0()
                    .size(size)
                    .rounded(radius)
                    .object_fit(ObjectFit::Cover)
            }))
    }
}
