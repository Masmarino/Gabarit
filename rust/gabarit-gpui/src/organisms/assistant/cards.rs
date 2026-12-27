use crate::surfaces::GCard;
use crate::theme::ActiveTheme;
use crate::tokens::text;
use crate::zoom::GScaledText;
use gpui::{
    AnyElement, App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, div, px,
};

#[derive(IntoElement)]
pub struct GAssistantOffer {
    title: SharedString,
    detail: SharedString,
    scale: f32,
    children: Vec<AnyElement>,
}

impl GAssistantOffer {
    pub fn new(title: impl Into<SharedString>, detail: impl Into<SharedString>) -> Self {
        GAssistantOffer {
            title: title.into(),
            detail: detail.into(),
            scale: 1.,
            children: Vec::new(),
        }
    }

    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }
}

impl ParentElement for GAssistantOffer {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for GAssistantOffer {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let scale = self.scale;
        let k = |points: f32| px(points * scale);
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(k(10.))
            .pt(k(8.))
            .child(
                div()
                    .g_text_at(scale, text::HEADLINE)
                    .text_color(colors.text_primary)
                    .child(self.title),
            )
            .child(
                div()
                    .g_text_at(scale, text::CALLOUT)
                    .text_color(colors.text_secondary)
                    .child(self.detail),
            )
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .py(k(4.))
                    .rounded(k(14.))
                    .bg(colors.surface)
                    .border(k(1.))
                    .border_color(colors.hairline)
                    .children(self.children),
            )
    }
}

#[derive(IntoElement)]
pub struct GAssistantWelcome {
    title: SharedString,
    message: SharedString,
    note: Option<SharedString>,
    logo: Option<AnyElement>,
    scale: f32,
    children: Vec<AnyElement>,
}

impl GAssistantWelcome {
    pub fn new(title: impl Into<SharedString>, message: impl Into<SharedString>) -> Self {
        GAssistantWelcome {
            title: title.into(),
            message: message.into(),
            note: None,
            logo: None,
            scale: 1.,
            children: Vec::new(),
        }
    }

    pub fn logo(mut self, logo: impl IntoElement) -> Self {
        self.logo = Some(logo.into_any_element());
        self
    }

    pub fn note(mut self, note: impl Into<SharedString>) -> Self {
        self.note = Some(note.into());
        self
    }

    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }
}

impl ParentElement for GAssistantWelcome {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for GAssistantWelcome {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let scale = self.scale;
        let k = |points: f32| px(points * scale);
        div()
            .flex()
            .flex_col()
            .gap(k(16.))
            .w_full()
            .child(
                GCard::new(cx)
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(k(12.))
                    .w_full()
                    .py(k(28.))
                    .px(k(18.))
                    .children(self.logo)
                    .child(
                        div()
                            .g_text_at(scale, text::TITLE_3)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(colors.text_primary)
                            .child(self.title),
                    )
                    .child(
                        div()
                            .g_text_at(scale, text::CALLOUT)
                            .text_color(colors.text_secondary)
                            .text_center()
                            .child(self.message),
                    ),
            )
            .children(self.children)
            .children(self.note.map(|note| {
                div()
                    .g_text_at(scale, text::CAPTION)
                    .text_color(colors.text_secondary)
                    .text_center()
                    .child(note)
            }))
    }
}

#[derive(IntoElement)]
pub struct GInstallCard {
    title: SharedString,
    message: SharedString,
    mark: Option<AnyElement>,
    progress: Option<AnyElement>,
    note: Option<SharedString>,
    scale: f32,
    children: Vec<AnyElement>,
}

impl GInstallCard {
    pub fn new(title: impl Into<SharedString>, message: impl Into<SharedString>) -> Self {
        GInstallCard {
            title: title.into(),
            message: message.into(),
            mark: None,
            progress: None,
            note: None,
            scale: 1.,
            children: Vec::new(),
        }
    }

    pub fn mark(mut self, mark: impl IntoElement) -> Self {
        self.mark = Some(mark.into_any_element());
        self
    }

    pub fn progress(mut self, progress: Option<impl IntoElement>) -> Self {
        self.progress = progress.map(|p| p.into_any_element());
        self
    }

    pub fn note(mut self, note: Option<impl Into<SharedString>>) -> Self {
        self.note = note.map(Into::into);
        self
    }

    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }
}

impl ParentElement for GInstallCard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for GInstallCard {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let scale = self.scale;
        let k = |points: f32| px(points * scale);
        GCard::new(cx)
            .flex()
            .flex_col()
            .gap(k(10.))
            .p(k(14.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(k(8.))
                    .children(self.mark)
                    .child(
                        div()
                            .g_text_at(scale, text::HEADLINE)
                            .text_color(colors.text_primary)
                            .child(self.title),
                    ),
            )
            .child(
                div()
                    .g_text_at(scale, text::CALLOUT)
                    .text_color(colors.text_secondary)
                    .child(self.message),
            )
            .children(self.progress)
            .children(self.note.map(|note| {
                div()
                    .g_text_at(scale, text::CAPTION)
                    .text_color(colors.text_discret)
                    .child(note)
            }))
            .child(div().flex().gap(k(8.)).children(self.children))
    }
}
