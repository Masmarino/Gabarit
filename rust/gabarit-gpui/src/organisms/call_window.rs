use std::rc::Rc;

use gpui::{
    AnyElement, App, BoxShadow, ClickEvent, Div, ElementId, ImageSource, IntoElement, ObjectFit,
    ParentElement, RenderOnce, Role, SharedString, Stateful, StatefulInteractiveElement, Styled,
    StyledImage, Window, div, img, prelude::*, px,
};

use crate::button::ClickHandler;
use crate::corners::{self, GCorners as _};
use crate::glass;
use crate::hover::GHover;
use crate::keyboard::GReachable;
use crate::theme::{ActiveTheme, GTextExt, black};
use crate::tokens::text;

pub fn call_window(id: impl Into<ElementId>, cx: &App) -> Stateful<Div> {
    glass::regular_panel(cx)
        .bg(cx.theme().colors.background)
        .shadow(vec![
            BoxShadow::new(px(0.), px(10.), black(0.28)).blur_radius(px(30.)),
        ])
        .id(id)
        .w(px(300.))
        .p(px(18.))
        .rounded(px(18.))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(10.))
}

#[derive(IntoElement, Default)]
pub struct GCallPictures {
    pictures: Vec<(ImageSource, Option<AnyElement>)>,
    own: Option<ImageSource>,
}

impl GCallPictures {
    pub fn new() -> Self {
        GCallPictures::default()
    }

    pub fn picture(mut self, picture: impl Into<ImageSource>, probe: impl IntoElement) -> Self {
        self.pictures
            .push((picture.into(), Some(probe.into_any_element())));
        self
    }

    pub fn own(mut self, own: Option<impl Into<ImageSource>>) -> Self {
        self.own = own.map(Into::into);
        self
    }
}

impl RenderOnce for GCallPictures {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        const RADIUS: f32 = 12.;
        const OWN_RADIUS: f32 = 6.;
        let count = self.pictures.len();
        // GPUI clips a child to a rectangle only.
        div()
            .relative()
            .w(px(264.))
            .h(px(149.))
            .rounded(px(RADIUS))
            .overflow_hidden()
            .bg(black(1.))
            .child(
                div()
                    .flex()
                    .size_full()
                    .children(self.pictures.into_iter().enumerate().map(
                        |(rank, (picture, probe))| {
                            div()
                                .relative()
                                .flex_1()
                                .h_full()
                                .child(
                                    img(picture)
                                        .absolute()
                                        .top_0()
                                        .left_0()
                                        .size_full()
                                        .corners(corners::in_row(rank, count, RADIUS))
                                        .object_fit(ObjectFit::Cover),
                                )
                                .children(probe)
                        },
                    )),
            )
            .children(self.own.map(|own| {
                div()
                    .absolute()
                    .right(px(8.))
                    .bottom(px(8.))
                    .w(px(72.))
                    .h(px(41.))
                    .rounded(px(OWN_RADIUS))
                    .overflow_hidden()
                    .child(
                        corners::rounded_image(own, OWN_RADIUS)
                            .absolute()
                            .top_0()
                            .left_0()
                            .size_full(),
                    )
            }))
    }
}

#[derive(IntoElement, Default)]
pub struct GDeviceList {
    rows: Vec<Row>,
}

enum Row {
    Kind(SharedString),
    Device(ElementId, SharedString, ClickHandler),
}

impl GDeviceList {
    pub fn new() -> Self {
        GDeviceList::default()
    }

    pub fn kind(mut self, kind: impl Into<SharedString>) -> Self {
        self.rows.push(Row::Kind(kind.into()));
        self
    }

    pub fn device(
        mut self,
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        pick: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.rows
            .push(Row::Device(id.into(), name.into(), Rc::new(pick)));
        self
    }
}

impl RenderOnce for GDeviceList {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(2.))
            .children(self.rows.into_iter().map(|row| {
                match row {
                    Row::Kind(kind) => div()
                        .g_text(text::CAPTION)
                        .text_color(colors.text_secondary)
                        .child(kind)
                        .into_any_element(),
                    Row::Device(id, name, pick) => div()
                        .id(id)
                        .role(Role::Button)
                        .aria_label(name.clone())
                        .reachable(cx)
                        .w_full()
                        .px(px(8.))
                        .py(px(4.))
                        .rounded(px(8.))
                        .cursor_pointer()
                        .hover_veil_of(colors.hairline)
                        .g_text(text::CALLOUT)
                        .text_color(colors.text_primary)
                        .on_click(move |event, window, cx| pick(event, window, cx))
                        .child(name)
                        .into_any_element(),
                }
            }))
    }
}
