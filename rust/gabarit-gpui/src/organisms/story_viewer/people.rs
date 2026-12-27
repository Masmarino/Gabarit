use crate::assets::icon;
use crate::button::ClickHandler;
use crate::hover::{GHover, GHoverBox};
use crate::keyboard::GReachable;
use crate::text_field::{GFieldFrame, GTextInput};
use crate::theme::{ActiveTheme, GTextExt, black, white};
use crate::tokens::text;
use gpui::{
    AnyElement, App, ClickEvent, ElementId, Entity, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, Styled, Window, div, prelude::*, px,
};
use std::rc::Rc;

#[derive(IntoElement)]
pub struct GStoryViews {
    empty: SharedString,
    people: Vec<(AnyElement, SharedString, SharedString)>,
}

impl GStoryViews {
    pub fn new(empty: impl Into<SharedString>) -> Self {
        GStoryViews {
            empty: empty.into(),
            people: Vec::new(),
        }
    }

    pub fn person(
        mut self,
        picture: impl IntoElement,
        name: impl Into<SharedString>,
        when: impl Into<SharedString>,
    ) -> Self {
        self.people
            .push((picture.into_any_element(), name.into(), when.into()));
        self
    }
}

impl RenderOnce for GStoryViews {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let nobody = self.people.is_empty();
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .p(px(12.))
            .rounded(px(14.))
            .bg(black(0.45))
            .when(nobody, |panel| {
                panel.child(
                    div()
                        .g_text(text::CALLOUT)
                        .text_color(white(0.85))
                        .child(self.empty),
                )
            })
            .children(self.people.into_iter().map(|(picture, name, when)| {
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(picture)
                    .child(
                        div()
                            .flex_1()
                            .g_text(text::CALLOUT)
                            .text_color(white(0.95))
                            .child(name),
                    )
                    .child(
                        div()
                            .g_text(text::CAPTION)
                            .text_color(white(0.7))
                            .child(when),
                    )
            }))
    }
}

#[derive(IntoElement)]
pub struct GStoryReply {
    input: Entity<GTextInput>,
}

impl GStoryReply {
    pub fn new(input: Entity<GTextInput>) -> Self {
        GStoryReply { input }
    }
}

impl RenderOnce for GStoryReply {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .px(px(14.))
            .py(px(8.))
            .rounded(px(18.))
            .bg(black(0.35))
            .border_1()
            .border_color(white(0.4))
            .text_color(white(0.95))
            .bordered_field(&self.input, white(0.8), cx)
            .child(GFieldFrame::new(self.input.clone()).bare())
    }
}

#[derive(IntoElement)]
pub struct GStoryPerson {
    id: ElementId,
    name: SharedString,
    said: SharedString,
    picture: AnyElement,
    reachable: bool,
    add: Option<(ElementId, SharedString, ClickHandler)>,
    click: Option<ClickHandler>,
}

impl GStoryPerson {
    pub fn new(
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        said: impl Into<SharedString>,
        picture: impl IntoElement,
    ) -> Self {
        GStoryPerson {
            id: id.into(),
            name: name.into(),
            said: said.into(),
            picture: picture.into_any_element(),
            reachable: true,
            add: None,
            click: None,
        }
    }

    pub fn add(
        mut self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        alone: bool,
        add: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.reachable = !alone;
        self.add = Some((id.into(), label.into(), Rc::new(add)));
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

impl RenderOnce for GStoryPerson {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let add = self.add.map(|(id, label, add)| {
            div()
                .id(id)
                .absolute()
                .right(px(-2.))
                .bottom(px(-2.))
                .flex()
                .items_center()
                .justify_center()
                .size(px(22.))
                .rounded_full()
                .bg(colors.accent)
                .border_2()
                .border_color(colors.surface)
                .role(Role::Button)
                .aria_label(label)
                .reachable(cx)
                .cursor_pointer()
                .on_click(move |event, window, cx| {
                    cx.stop_propagation();
                    add(event, window, cx);
                })
                .child(icon("plus", px(12.), colors.on_primary))
        });
        div()
            .id(self.id)
            .flex()
            .flex_col()
            .items_center()
            .gap(px(5.))
            .w(px(76.))
            .flex_none()
            .rounded(px(12.))
            .hover_veil(cx)
            .role(Role::Button)
            .aria_label(self.said)
            .when(self.reachable, |person| person.reachable(cx))
            .cursor_pointer()
            .when_some(self.click, |person, click| {
                person.on_click(move |event, window, cx| click(event, window, cx))
            })
            .child(div().relative().child(self.picture).children(add))
            .child(
                div()
                    .g_text(text::CAPTION)
                    .text_color(colors.text_secondary)
                    .whitespace_nowrap()
                    .child(self.name),
            )
    }
}
