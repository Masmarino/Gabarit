use crate::GIconButton;
use crate::button::ClickHandler;
use crate::corners;
use crate::icon;
use crate::motion::{GMotion, GMotionExt};
use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::text;
use gpui::{
    App, ClickEvent, ImageSource, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, div, prelude::FluentBuilder as _, prelude::*, px,
};
use std::rc::Rc;

#[derive(IntoElement)]
pub struct GAttachment {
    key: SharedString,
    name: SharedString,
    size: SharedString,
    icon: &'static str,
    picture: Option<ImageSource>,
    label: Option<SharedString>,
    remove: Option<(SharedString, ClickHandler)>,
    open: Option<ClickHandler>,
}

impl GAttachment {
    pub fn new(
        key: impl Into<SharedString>,
        icon: &'static str,
        name: impl Into<SharedString>,
        size: impl Into<SharedString>,
    ) -> Self {
        GAttachment {
            key: key.into(),
            name: name.into(),
            size: size.into(),
            icon,
            picture: None,
            label: None,
            remove: None,
            open: None,
        }
    }

    pub fn picture(mut self, picture: impl Into<ImageSource>) -> Self {
        self.picture = Some(picture.into());
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn on_open(mut self, open: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.open = Some(Rc::new(open));
        self
    }

    pub fn on_remove(
        mut self,
        label: impl Into<SharedString>,
        remove: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.remove = Some((label.into(), Rc::new(remove)));
        self
    }
}

impl RenderOnce for GAttachment {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let remove = self.remove.map(|(label, remove)| {
            GIconButton::new("g-attachment-remove", "x", label)
                .size(22.)
                .on_click(move |event, window, cx| {
                    cx.stop_propagation();
                    remove(event, window, cx);
                })
        });
        let tile = div()
            .id(SharedString::from(format!("g-attachment-{}", self.key)))
            .border_1()
            .border_color(colors.hairline)
            .when_some(self.label, |tile, label| tile.aria_label(label))
            .when_some(self.open, |tile, open| {
                tile.cursor_pointer()
                    .on_click(move |event, window, cx| open(event, window, cx))
            });
        let tile = match self.picture {
            Some(picture) => tile
                .relative()
                .size(px(72.))
                .rounded(px(12.))
                .child(
                    corners::rounded_image(picture, 11.)
                        .size_full()
                        .aspect_square(),
                )
                .children(remove.map(|remove| {
                    div()
                        .absolute()
                        .top(px(3.))
                        .right(px(3.))
                        .rounded_full()
                        .bg(gpui::black().opacity(0.55))
                        .text_color(gpui::white())
                        .child(remove)
                })),
            None => tile
                .flex()
                .items_center()
                .gap(px(8.))
                .pl(px(10.))
                .pr(px(4.))
                .py(px(4.))
                .rounded(px(10.))
                .bg(colors.surface)
                .child(icon(self.icon, px(15.), colors.text_secondary))
                .child(
                    div()
                        .g_text(text::CALLOUT)
                        .text_color(colors.text_primary)
                        .child(self.name),
                )
                .child(
                    div()
                        .g_text(text::CAPTION)
                        .text_color(colors.text_discret)
                        .child(self.size),
                )
                .children(remove),
        };
        tile.g_enter(self.key, GMotion::pop(), cx)
    }
}
