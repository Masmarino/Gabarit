use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, ImageSource, IntoElement, ObjectFit, ParentElement, RenderOnce,
    Role, SharedString, Styled, StyledImage, Window, div, img, prelude::*, px,
};

use crate::assets::icon;
use crate::button::ClickHandler;
use crate::hover::GHover;
use crate::keyboard::{GReachable, focus_ring_on_dark};
use crate::stage;
use crate::tokens::text;

#[derive(IntoElement)]
pub struct GSourceTile {
    id: ElementId,
    icon: &'static str,
    name: SharedString,
    said: Option<SharedString>,
    picture: Option<ImageSource>,
    click: Option<ClickHandler>,
}

impl GSourceTile {
    pub fn new(
        id: impl Into<ElementId>,
        icon: &'static str,
        name: impl Into<SharedString>,
    ) -> Self {
        GSourceTile {
            id: id.into(),
            icon,
            name: name.into(),
            said: None,
            picture: None,
            click: None,
        }
    }

    pub fn said(mut self, said: impl Into<SharedString>) -> Self {
        self.said = Some(said.into());
        self
    }

    pub fn picture(mut self, picture: Option<impl Into<ImageSource>>) -> Self {
        self.picture = picture.map(Into::into);
        self
    }

    pub fn on_click(
        mut self,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.click = Some(Rc::new(click));
        self
    }
}

impl RenderOnce for GSourceTile {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let shown = match self.picture {
            Some(picture) => div()
                .flex()
                .size_full()
                .child(
                    img(picture)
                        .size_full()
                        .object_fit(ObjectFit::Contain)
                        .rounded(px(6.)),
                )
                .into_any_element(),
            None => icon(self.icon, px(26.), stage::ink_3()).into_any_element(),
        };
        div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(self.said.unwrap_or_else(|| self.name.clone()))
            .reachable_with(focus_ring_on_dark())
            .w(px(188.))
            .p(px(6.))
            .rounded(px(10.))
            .hover_veil_of(stage::edge())
            .flex()
            .flex_col()
            .gap(px(6.))
            .cursor_pointer()
            .when_some(self.click, |tile, click| {
                tile.on_click(move |event, window, cx| click(event, window, cx))
            })
            .child(
                div()
                    .h(px(99.))
                    .rounded(px(6.))
                    .bg(stage::raised())
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(shown),
            )
            .child(stage::one_line(
                self.name,
                text::CAPTION,
                stage::ink(),
                false,
            ))
    }
}
