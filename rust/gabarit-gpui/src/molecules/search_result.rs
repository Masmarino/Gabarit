use std::ops::Range;
use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, HighlightStyle, IntoElement, ParentElement,
    RenderOnce, SharedString, Styled, StyledText, Window, div, prelude::FluentBuilder as _,
    prelude::*, px,
};

use crate::button::ClickHandler;
use crate::hover::GHover as _;
use crate::theme::{ActiveTheme, GTextExt, alpha};
use crate::tokens::{radius, text};

pub fn found(text: impl Into<SharedString>, ranges: &[Range<usize>], cx: &App) -> StyledText {
    let colors = cx.theme().colors;
    let style = HighlightStyle {
        color: Some(colors.text_primary),
        font_weight: Some(FontWeight::BOLD),
        background_color: Some(alpha(colors.accent, 0.18)),
        ..Default::default()
    };
    StyledText::new(text).with_highlights(ranges.iter().map(|range| (range.clone(), style)))
}

#[derive(IntoElement)]
pub struct GSearchResult {
    id: ElementId,
    portrait: AnyElement,
    title: SharedString,
    place: Option<SharedString>,
    time: Option<SharedString>,
    excerpt: Option<StyledText>,
    click: Option<ClickHandler>,
}

impl GSearchResult {
    pub fn new(
        id: impl Into<ElementId>,
        portrait: impl IntoElement,
        title: impl Into<SharedString>,
    ) -> Self {
        GSearchResult {
            id: id.into(),
            portrait: portrait.into_any_element(),
            title: title.into(),
            place: None,
            time: None,
            excerpt: None,
            click: None,
        }
    }

    pub fn place(mut self, place: Option<impl Into<SharedString>>) -> Self {
        self.place = place.map(Into::into);
        self
    }

    pub fn time(mut self, time: Option<impl Into<SharedString>>) -> Self {
        self.time = time.map(Into::into);
        self
    }

    pub fn excerpt(mut self, excerpt: Option<StyledText>) -> Self {
        self.excerpt = excerpt;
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

impl RenderOnce for GSearchResult {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        div()
            .id(self.id)
            .flex()
            .items_start()
            .gap(px(10.))
            .mx(px(4.))
            .px(px(12.))
            .py(px(8.))
            .rounded(px(radius::SM))
            .cursor_pointer()
            .hover_veil_of(colors.row_hover)
            .when_some(self.click, |row, click| {
                row.on_click(move |event, window, cx| click(event, window, cx))
            })
            .child(div().flex_none().size(px(32.)).child(self.portrait))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .flex()
                            .items_baseline()
                            .gap(px(6.))
                            .child(
                                div()
                                    .flex_none()
                                    .max_w(px(200.))
                                    .truncate()
                                    .g_text(text::BODY)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(colors.text_primary)
                                    .child(self.title),
                            )
                            .children(self.place.map(|place| {
                                div()
                                    .min_w_0()
                                    .truncate()
                                    .g_text(text::CALLOUT)
                                    .text_color(colors.text_discret)
                                    .child(place)
                            }))
                            .child(div().flex_1())
                            .children(self.time.map(|time| {
                                div()
                                    .flex_none()
                                    .g_text(text::CAPTION)
                                    .text_color(colors.text_discret)
                                    .child(time)
                            })),
                    )
                    .children(self.excerpt.map(|excerpt| {
                        div()
                            .g_text(text::CALLOUT)
                            .text_color(colors.text_secondary)
                            .line_clamp(3)
                            .child(excerpt)
                    })),
            )
    }
}

#[derive(IntoElement)]
pub struct GSuggestionRow {
    id: ElementId,
    title: SharedString,
    leading: Option<AnyElement>,
    leading_width: f32,
    detail: Option<SharedString>,
    below: Option<(Option<SharedString>, SharedString)>,
    highlighted: bool,
    click: Option<ClickHandler>,
}

impl GSuggestionRow {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        GSuggestionRow {
            id: id.into(),
            title: title.into(),
            leading: None,
            leading_width: 24.,
            detail: None,
            below: None,
            highlighted: false,
            click: None,
        }
    }

    pub fn leading(mut self, width: f32, leading: impl IntoElement) -> Self {
        self.leading = Some(leading.into_any_element());
        self.leading_width = width;
        self
    }

    pub fn detail(mut self, detail: Option<impl Into<SharedString>>) -> Self {
        self.detail = detail.map(Into::into);
        self
    }

    pub fn below(
        mut self,
        strong: Option<impl Into<SharedString>>,
        detail: impl Into<SharedString>,
    ) -> Self {
        self.below = Some((strong.map(Into::into), detail.into()));
        self
    }

    pub fn highlighted(mut self, highlighted: bool) -> Self {
        self.highlighted = highlighted;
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

impl RenderOnce for GSuggestionRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let title = div()
            .g_text(text::BODY)
            .text_color(colors.text_primary)
            .child(self.title);
        let two_lines = self.below.is_some();
        div()
            .id(self.id)
            .flex()
            .items_center()
            .gap(px(if two_lines { 12. } else { 10. }))
            .px(px(10.))
            .py(px(6.))
            .rounded(px(radius::SM))
            .cursor_pointer()
            .when(self.highlighted, |row| row.bg(colors.hover))
            .hover_veil_of(colors.row_hover)
            .when_some(self.click, |row, click| {
                row.on_click(move |event, window, cx| click(event, window, cx))
            })
            .children(self.leading.map(|leading| {
                div()
                    .w(px(self.leading_width))
                    .flex()
                    .flex_none()
                    .justify_center()
                    .child(leading)
            }))
            .map(|row| match self.below {
                Some((strong, detail)) => row.child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(1.))
                        .child(title)
                        .child(
                            div()
                                .flex()
                                .g_text(text::CALLOUT)
                                .truncate()
                                .children(strong.map(|strong| {
                                    div()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(colors.text_secondary)
                                        .child(strong)
                                }))
                                .child(div().text_color(colors.text_discret).child(detail)),
                        ),
                ),
                None => row.child(title.flex_none().truncate()),
            })
            .children(self.detail.map(|detail| {
                div()
                    .flex_1()
                    .min_w_0()
                    .g_text(text::CALLOUT)
                    .text_color(colors.text_discret)
                    .truncate()
                    .child(detail)
            }))
    }
}
