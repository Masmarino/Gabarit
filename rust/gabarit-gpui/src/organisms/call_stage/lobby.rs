use crate::assets::icon;
use crate::stage;
use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::text;
use gpui::{
    AnyElement, App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div,
    prelude::*, px,
};

#[derive(IntoElement)]
pub struct GCallLobby {
    icon: &'static str,
    title: SharedString,
    empty: SharedString,
    note: Option<(&'static str, SharedString)>,
    faces: Vec<AnyElement>,
    names: Option<SharedString>,
    action: Option<AnyElement>,
}

impl GCallLobby {
    pub fn new(
        icon: &'static str,
        title: impl Into<SharedString>,
        empty: impl Into<SharedString>,
    ) -> Self {
        GCallLobby {
            icon,
            title: title.into(),
            empty: empty.into(),
            note: None,
            faces: Vec::new(),
            names: None,
            action: None,
        }
    }

    pub fn people(
        mut self,
        names: Option<impl Into<SharedString>>,
        faces: Vec<AnyElement>,
    ) -> Self {
        self.names = names.map(Into::into);
        self.faces = faces;
        self
    }

    pub fn note(mut self, icon: &'static str, note: impl Into<SharedString>) -> Self {
        self.note = Some((icon, note.into()));
        self
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }
}

impl RenderOnce for GCallLobby {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(16.))
            .p(px(24.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(72.))
                    .rounded_full()
                    .border_1()
                    .border_color(stage::edge())
                    .child(icon(self.icon, px(30.), cx.theme().colors.accent)),
            )
            .child(
                div()
                    .g_text(text::TITLE_3)
                    .text_color(stage::ink())
                    .child(self.title),
            )
            .child(match self.names {
                None => div()
                    .g_text(text::CALLOUT)
                    .text_color(stage::ink_3())
                    .child(self.empty),
                Some(names) => div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(10.))
                    .child(div().flex().children(
                        self.faces.into_iter().enumerate().map(|(at, face)| {
                            div().when(at > 0, |face| face.ml(px(-8.))).child(face)
                        }),
                    ))
                    .child(
                        div()
                            .g_text(text::CALLOUT)
                            .text_color(stage::ink_2())
                            .child(names),
                    ),
            })
            .children(self.note.map(|(symbol, note)| {
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .g_text(text::CAPTION)
                    .text_color(stage::ink_3())
                    .child(icon(symbol, px(12.), stage::ink_3()))
                    .child(note)
            }))
            .children(self.action)
    }
}
