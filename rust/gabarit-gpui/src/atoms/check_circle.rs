use std::rc::Rc;

use gpui::{
    App, ClickEvent, Hsla, IntoElement, ParentElement, RenderOnce, Role, SharedString, Styled,
    Toggled, Window, div, prelude::*, px,
};

use crate::assets::icon;
use crate::button::ClickHandler;
use crate::hover::GHover;
use crate::keyboard::GReachable;
use crate::motion::{GMotion, GMotionExt};
use crate::theme::ActiveTheme;

#[derive(IntoElement)]
pub struct GCheckCircle {
    id: SharedString,
    name: SharedString,
    done: bool,
    size: f32,
    tint: Option<Hsla>,
    click: Option<ClickHandler>,
}

impl GCheckCircle {
    pub fn new(id: impl Into<SharedString>, name: impl Into<SharedString>, done: bool) -> Self {
        GCheckCircle {
            id: id.into(),
            name: name.into(),
            done,
            size: 20.,
            tint: None,
            click: None,
        }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn tint(mut self, tint: impl Into<Hsla>) -> Self {
        self.tint = Some(tint.into());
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

impl RenderOnce for GCheckCircle {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let (symbol, tint) = if self.done {
            ("check-circle-fill", colors.success)
        } else {
            ("circle", colors.text_discret)
        };
        let circle = div()
            .id(self.id.clone())
            .role(Role::CheckBox)
            .aria_label(self.name)
            .aria_toggled(if self.done {
                Toggled::True
            } else {
                Toggled::False
            })
            .flex_none()
            .when_some(self.click, |circle, click| {
                circle
                    .reachable(cx)
                    .cursor_pointer()
                    .hover_dim()
                    .on_click(move |event, window, cx| click(event, window, cx))
            })
            .child(icon(symbol, px(self.size), self.tint.unwrap_or(tint)));
        if self.done {
            circle
                .g_enter(
                    SharedString::from(format!("{}-done", self.id)),
                    GMotion::pop(),
                    cx,
                )
                .into_any_element()
        } else {
            circle.into_any_element()
        }
    }
}
