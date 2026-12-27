use crate::button::ClickHandler;
use crate::glass::{self, GGlassDensity, GMaterial};
use crate::hover::GHover as _;
use crate::keyboard::GReachable as _;
use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::text;
use gpui::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, Hsla, IntoElement, ParentElement,
    RenderOnce, SharedString, Styled, Window, div, prelude::FluentBuilder as _, prelude::*, px,
};
use std::rc::Rc;

#[derive(IntoElement)]
pub struct GCompletion {
    id: ElementId,
    portrait: AnyElement,
    name: SharedString,
    label: Option<SharedString>,
    color: Option<Hsla>,
    detail: Option<SharedString>,
    chosen: bool,
    click: Option<ClickHandler>,
}

impl GCompletion {
    pub fn new(
        id: impl Into<ElementId>,
        portrait: impl IntoElement,
        name: impl Into<SharedString>,
    ) -> Self {
        GCompletion {
            id: id.into(),
            portrait: portrait.into_any_element(),
            name: name.into(),
            label: None,
            color: None,
            detail: None,
            chosen: false,
            click: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    pub fn detail(mut self, detail: Option<impl Into<SharedString>>) -> Self {
        self.detail = detail.map(Into::into);
        self
    }

    pub fn chosen(mut self, chosen: bool) -> Self {
        self.chosen = chosen;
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

impl RenderOnce for GCompletion {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        div()
            .id(self.id)
            .role(gpui::Role::ListItem)
            .aria_label(self.label.unwrap_or(self.name.clone()))
            .aria_selected(self.chosen)
            .reachable(cx)
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(8.))
            .py(px(5.))
            .rounded(px(8.))
            .cursor_pointer()
            .when(self.chosen, |row| row.bg(colors.row_hover))
            .hover_veil_of(colors.row_hover)
            .when_some(self.click, |row, click| {
                row.on_click(move |event, window, cx| click(event, window, cx))
            })
            .child(self.portrait)
            .child(
                div()
                    .g_text(text::BODY)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(self.color.unwrap_or(colors.text_primary))
                    .child(self.name),
            )
            .children(self.detail.map(|detail| {
                div()
                    .g_text(text::CAPTION)
                    .text_color(colors.text_discret)
                    .child(detail)
            }))
    }
}

#[derive(IntoElement)]
pub struct GCompletionList {
    title: SharedString,
    rows: Vec<GCompletion>,
}

impl GCompletionList {
    pub fn new(title: impl Into<SharedString>, rows: Vec<GCompletion>) -> Self {
        GCompletionList {
            title: title.into(),
            rows,
        }
    }
}

impl RenderOnce for GCompletionList {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        glass::panel(GMaterial::content(GGlassDensity::Thick), 12., cx)
            .flex()
            .flex_col()
            .mx(px(14.))
            .mb(px(6.))
            .p(px(4.))
            .child(
                div()
                    .px(px(8.))
                    .py(px(4.))
                    .g_text(text::CAPTION)
                    .text_color(colors.text_discret)
                    .child(self.title),
            )
            .children(self.rows)
    }
}
