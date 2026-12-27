use super::chosen;
use crate::assets::icon;
use crate::button::ClickHandler;
use crate::keyboard::GReachable;
use crate::motion;
use crate::theme::{ActiveTheme, GTextExt, white};
use crate::tokens::text;
use gpui::{
    AnyElement, App, ClickEvent, FontWeight, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, Styled, Window, div, prelude::*, px,
};
use std::rc::Rc;

#[derive(IntoElement)]
pub struct GChannelRow {
    id: SharedString,
    title: SharedString,
    icon: &'static str,
    label: Option<SharedString>,
    description: Option<SharedString>,
    news: bool,
    faded: bool,
    selected: bool,
    trailing: Vec<AnyElement>,
    click: Option<ClickHandler>,
}

impl GChannelRow {
    pub fn new(
        id: impl Into<SharedString>,
        title: impl Into<SharedString>,
        icon: &'static str,
    ) -> Self {
        GChannelRow {
            id: id.into(),
            title: title.into(),
            icon,
            label: None,
            description: None,
            news: false,
            faded: false,
            selected: false,
            trailing: Vec::new(),
            click: None,
        }
    }

    pub fn news(mut self, news: bool) -> Self {
        self.news = news;
        self
    }

    pub fn faded(mut self, faded: bool) -> Self {
        self.faded = faded;
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn description(mut self, description: Option<impl Into<SharedString>>) -> Self {
        self.description = description.map(Into::into);
        self
    }

    pub fn mark(mut self, mark: Option<impl IntoElement>) -> Self {
        self.trailing.extend(mark.map(|m| m.into_any_element()));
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

impl RenderOnce for GChannelRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let selected = self.selected;
        let strong = selected || self.news;
        let hover = if cx.theme().is_dark() {
            white(0.05)
        } else {
            cx.theme().colors.row_hover
        };
        div()
            .id(self.id)
            .relative()
            .flex()
            .items_center()
            .gap(px(8.))
            .mx(px(8.))
            .px(px(8.))
            .h(px(32.))
            .rounded(px(9.))
            .child(motion::fading_layer(
                "g-channel-chosen",
                selected,
                chosen(cx),
                px(9.),
            ))
            .when(!selected, |row| row.hover(move |style| style.bg(hover)))
            .when(self.faded && !selected, |row| row.opacity(0.55))
            .cursor_pointer()
            .role(Role::ListItem)
            .aria_label(self.label.unwrap_or(self.title.clone()))
            .when_some(self.description, |row, told| row.aria_description(told))
            .aria_selected(selected)
            .reachable(cx)
            .when_some(self.click, |row, click| {
                row.on_click(move |event, window, cx| click(event, window, cx))
            })
            .child(icon(
                self.icon,
                px(16.),
                if selected {
                    colors.accent
                } else if self.news {
                    colors.text_primary
                } else {
                    colors.text_secondary
                },
            ))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .g_text(text::BODY)
                    .font_weight(if strong {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::NORMAL
                    })
                    .text_color(if strong {
                        colors.text_primary
                    } else {
                        colors.text_secondary
                    })
                    .truncate()
                    .child(self.title),
            )
            .children(self.trailing)
    }
}
