use crate::button::ClickHandler;
use crate::corners::rounded_image;
use crate::icon_button::GIconButton;
use crate::keyboard::{self, GReachable};
use crate::relief;
use crate::theme::{GTextExt, black, white};
use crate::tokens::text;
use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, FontWeight, Hsla, ImageSource, IntoElement,
    ParentElement, RenderOnce, Role, SharedString, Styled, Window, div, prelude::*, px, relative,
};
use std::rc::Rc;

const RADIUS: f32 = 22.;

#[derive(IntoElement)]
pub struct GStoryCard {
    id: SharedString,
    color: Hsla,
    picture: Option<ImageSource>,
    words: SharedString,
    lines: (usize, usize),
    head: Option<AnyElement>,
    foot: Vec<AnyElement>,
    back: Option<(SharedString, ClickHandler)>,
    next: Option<(SharedString, ClickHandler)>,
}

impl GStoryCard {
    pub fn new(id: impl Into<SharedString>, color: impl Into<Hsla>) -> Self {
        GStoryCard {
            id: id.into(),
            color: color.into(),
            picture: None,
            words: SharedString::default(),
            lines: (1, 0),
            head: None,
            foot: Vec::new(),
            back: None,
            next: None,
        }
    }

    pub fn picture(mut self, picture: Option<impl Into<ImageSource>>) -> Self {
        self.picture = picture.map(Into::into);
        self
    }

    pub fn words(mut self, words: impl Into<SharedString>) -> Self {
        self.words = words.into();
        self
    }

    pub fn lines(mut self, count: usize, at: usize) -> Self {
        self.lines = (count, at);
        self
    }

    pub fn head(mut self, head: impl IntoElement) -> Self {
        self.head = Some(head.into_any_element());
        self
    }

    pub fn foot(mut self, foot: impl IntoElement) -> Self {
        self.foot.push(foot.into_any_element());
        self
    }

    pub fn on_back(
        mut self,
        label: impl Into<SharedString>,
        back: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.back = Some((label.into(), Rc::new(back)));
        self
    }

    pub fn on_next(
        mut self,
        label: impl Into<SharedString>,
        next: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.next = Some((label.into(), Rc::new(next)));
        self
    }
}

impl RenderOnce for GStoryCard {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let over = || div().absolute().left_0().right_0();
        let pictured = self.picture.is_some();
        // GPUI clips a child to a rectangle only.
        let ground = match self.picture {
            Some(picture) => rounded_image(picture, RADIUS)
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .into_any_element(),
            None => div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .rounded(px(RADIUS))
                .bg(self.color)
                .into_any_element(),
        };
        let id = self.id.clone();
        let side = |name: &'static str, (label, click): (SharedString, ClickHandler)| {
            div()
                .id(SharedString::from(format!("{id}-{name}")))
                .role(Role::Button)
                .aria_label(label)
                .reachable_with(keyboard::focus_ring_on_dark())
                .absolute()
                .top(px(80.))
                .bottom(px(90.))
                .cursor_pointer()
                .on_click(move |event, window, cx| click(event, window, cx))
        };
        let (count, at) = self.lines;
        div()
            .id(self.id.clone())
            .relative()
            .w(px(380.))
            .h(px(660.))
            .max_h_full()
            .rounded(px(RADIUS))
            .overflow_hidden()
            .shadow(relief::floating_shadow())
            .child(ground)
            .when(!self.words.is_empty(), |card| {
                card.child(
                    over()
                        .top_0()
                        .h_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .p(px(28.))
                        .child(
                            div()
                                .text_size(px(if pictured { 20. } else { 28. }))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_center()
                                .text_color(white(1.))
                                .when(pictured, |words| {
                                    words.px(px(12.)).py(px(6.)).rounded(px(10.)).bg(black(0.4))
                                })
                                .child(self.words),
                        ),
                )
            })
            .children(
                self.back
                    .map(|back| side("back", back).left_0().w(relative(0.35))),
            )
            .children(
                self.next
                    .map(|next| side("next", next).right_0().w(relative(0.65))),
            )
            .child(
                over()
                    .top_0()
                    .flex()
                    .flex_col()
                    .gap(px(10.))
                    .p(px(12.))
                    .child(div().flex().gap(px(4.)).children((0..count).map(|i| {
                        div()
                            .flex_1()
                            .h(px(3.))
                            .rounded_full()
                            .bg(white(if i <= at { 0.95 } else { 0.35 }))
                    })))
                    .children(self.head),
            )
            .child(over().bottom_0().p(px(12.)).children(self.foot))
    }
}

pub fn story_head(
    picture: impl IntoElement,
    name: impl Into<SharedString>,
    when: impl Into<SharedString>,
    button: impl IntoElement,
) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(10.))
        .child(picture)
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .child(
                    div()
                        .g_text(text::HEADLINE)
                        .text_color(white(0.95))
                        .child(name.into()),
                )
                .child(
                    div()
                        .g_text(text::CAPTION)
                        .text_color(white(0.75))
                        .child(when.into()),
                ),
        )
        .child(button)
}

pub fn story_button(
    id: impl Into<ElementId>,
    icon: &'static str,
    label: impl Into<SharedString>,
) -> GIconButton {
    GIconButton::new(id, icon, label)
        .size(30.)
        .filled(black(0.3), white(0.95))
}

pub fn story_note(words: impl Into<SharedString>) -> Div {
    div()
        .g_text(text::CALLOUT)
        .text_color(white(0.9))
        .child(words.into())
}
