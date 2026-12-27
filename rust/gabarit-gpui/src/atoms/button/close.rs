use std::rc::Rc;

use gpui::{App, ClickEvent, ElementId, IntoElement, RenderOnce, SharedString, Window, prelude::*};

use super::ClickHandler;
use crate::icon_button::GIconButton;
use crate::relief::GPointer;

#[derive(IntoElement)]
pub struct GCloseButton {
    id: ElementId,
    label: SharedString,
    preview: Option<GPointer>,
    on_click: Option<ClickHandler>,
}

impl GCloseButton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        GCloseButton {
            id: id.into(),
            label: "Close".into(),
            preview: None,
            on_click: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn preview(mut self, preview: Option<GPointer>) -> Self {
        self.preview = preview;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for GCloseButton {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        GIconButton::new(self.id, "x", self.label)
            .on_frame()
            .size(30.)
            .preview(self.preview)
            .when_some(self.on_click, |cross, handler| {
                cross.on_click(move |event, window, cx| handler(event, window, cx))
            })
    }
}
