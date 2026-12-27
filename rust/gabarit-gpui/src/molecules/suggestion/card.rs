use crate::assets::icon;
use crate::button::ClickHandler;
use crate::hover::GHover;
use crate::keyboard::GReachable;
use crate::molecules::surfaces::GCard;
use crate::theme::{ActiveTheme, GTextExt, alpha};
use crate::tokens::text;
use crate::zoom::{GScaledText, scaled};
use gpui::{
    AnyElement, App, ClickEvent, FontWeight, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, StatefulInteractiveElement, Styled, Window, div, prelude::*, px,
};
use std::rc::Rc;

#[derive(IntoElement)]
pub struct GSuggestionCard {
    id: SharedString,
    title: SharedString,
    icon: SharedString,
    actions: Vec<AnyElement>,
    children: Vec<AnyElement>,
}

impl GSuggestionCard {
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        GSuggestionCard {
            id: id.into(),
            title: title.into(),
            icon: "sparkle-fill".into(),
            actions: Vec::new(),
            children: Vec::new(),
        }
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = icon.into();
        self
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }

    pub fn quiet(self, text: impl Into<SharedString>, cx: &App) -> Self {
        let ink = cx.theme().colors.text_secondary;
        self.child(div().text_color(ink).child(text.into()))
    }
}

impl ParentElement for GSuggestionCard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for GSuggestionCard {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        div()
            .id(self.id)
            .px(px(12.))
            .py(px(10.))
            .rounded(px(12.))
            .border_1()
            .border_color(alpha(colors.accent, 0.22))
            .bg(alpha(colors.accent, 0.04))
            .flex()
            .flex_col()
            .gap(px(6.))
            .g_text(text::CALLOUT)
            .text_color(colors.text_primary)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(icon(&self.icon, px(12.), colors.accent))
                    .child(
                        div()
                            .flex_1()
                            .g_text(text::CAPTION)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(colors.text_secondary)
                            .child(self.title),
                    )
                    .children(self.actions),
            )
            .children(self.children)
    }
}

#[derive(IntoElement)]
pub struct GSuggestionItem {
    id: SharedString,
    title: SharedString,
    name: Option<SharedString>,
    detail: Option<SharedString>,
    icon: Option<SharedString>,
    accepted: bool,
    trailing: Option<AnyElement>,
    click: Option<ClickHandler>,
}

impl GSuggestionItem {
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        GSuggestionItem {
            id: id.into(),
            title: title.into(),
            name: None,
            detail: None,
            icon: None,
            accepted: false,
            trailing: None,
            click: None,
        }
    }

    pub fn icon(mut self, icon: Option<impl Into<SharedString>>) -> Self {
        self.icon = icon.map(Into::into);
        self
    }

    pub fn detail(mut self, detail: Option<impl Into<SharedString>>) -> Self {
        self.detail = detail.map(Into::into);
        self
    }

    pub fn accepted(mut self, accepted: bool) -> Self {
        self.accepted = accepted;
        self
    }

    pub fn trailing(mut self, trailing: impl IntoElement) -> Self {
        self.trailing = Some(trailing.into_any_element());
        self
    }

    pub fn on_click(
        mut self,
        name: impl Into<SharedString>,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.name = Some(name.into());
        self.click = Some(Rc::new(click));
        self
    }
}

impl RenderOnce for GSuggestionItem {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let quiet = colors.text_secondary;
        let name = self.name;
        let end = if self.accepted {
            Some(icon("check", px(14.), colors.success).into_any_element())
        } else if self.click.is_some() {
            Some(icon("arrow-bend-up-right", px(13.), quiet).into_any_element())
        } else {
            self.trailing
        };
        div()
            .id(self.id)
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(6.))
            .py(px(4.))
            .mx(px(-6.))
            .rounded(px(8.))
            .when_some(self.click, |line, click| {
                line.role(Role::Button)
                    .aria_label(name.unwrap_or_else(|| self.title.clone()))
                    .reachable(cx)
                    .cursor_pointer()
                    .hover_veil_of(alpha(colors.accent, 0.08))
                    .on_click(move |event, window, cx| click(event, window, cx))
            })
            .children(self.icon.map(|name| icon(&name, px(14.), quiet)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(self.title)
                    .children(
                        self.detail.map(|detail| {
                            div().g_text(text::CAPTION).text_color(quiet).child(detail)
                        }),
                    ),
            )
            .children(end)
    }
}

#[derive(IntoElement)]
pub struct GApprovalCard {
    question: SharedString,
    scale: f32,
    answers: Vec<AnyElement>,
}

impl GApprovalCard {
    pub fn new(question: impl Into<SharedString>) -> Self {
        GApprovalCard {
            question: question.into(),
            scale: 1.,
            answers: Vec::new(),
        }
    }

    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }
}

impl ParentElement for GApprovalCard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.answers.extend(elements);
    }
}

impl RenderOnce for GApprovalCard {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = scaled(self.scale);
        GCard::new(cx)
            .flex()
            .flex_col()
            .gap(k(8.))
            .p(k(12.))
            .child(
                div()
                    .g_text_at(self.scale, text::BODY)
                    .text_color(cx.theme().colors.text_primary)
                    .child(self.question),
            )
            .child(div().flex().gap(k(8.)).children(self.answers))
    }
}
