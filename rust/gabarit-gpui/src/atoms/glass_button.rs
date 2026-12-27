use std::rc::Rc;

use gpui::{
    App, ClickEvent, CursorStyle, ElementId, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, Styled, Window, div, prelude::*, px,
};

use crate::assets::icon;
use crate::button::ClickHandler;
use crate::foundations::glass::{GMaterial, control_glass, hover_light};
use crate::relief::GPointer;
use crate::theme::ActiveTheme;

#[derive(IntoElement)]
pub struct GGlassButton {
    id: ElementId,
    icon: &'static str,
    label: SharedString,
    size: f32,
    preview: Option<GPointer>,
    on_click: Option<ClickHandler>,
}

impl GGlassButton {
    pub fn new(
        id: impl Into<ElementId>,
        icon: &'static str,
        label: impl Into<SharedString>,
    ) -> Self {
        GGlassButton {
            id: id.into(),
            icon,
            label: label.into(),
            size: 34.,
            preview: None,
            on_click: None,
        }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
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

impl RenderOnce for GGlassButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let veil = hover_light(cx);
        let follows = self.preview.is_none();
        let (held, press_state) = crate::motion::use_press(self.id.clone(), window, cx);
        let pressed = self.preview == Some(GPointer::Pressed) || (follows && held);
        let lit = self.preview == Some(GPointer::Hover);
        let radius = px(self.size / 2.);
        let foreground = if lit || pressed {
            colors.ink
        } else {
            colors.ink_2
        };
        let mut button = div()
            .relative()
            .rounded(radius)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(self.size))
            .id(self.id)
            .role(Role::Button)
            .aria_label(self.label.clone())
            .group("g-glass-button")
            .child(control_glass(
                "g-glass-button-glass",
                GMaterial::liquid(),
                radius,
                pressed,
                cx,
            ))
            .child(
                div()
                    .id("g-glass-button-veil")
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .rounded(radius)
                    .when(lit, |this| this.bg(veil))
                    .when(follows && !pressed, |this| {
                        this.group_hover("g-glass-button", move |style| style.bg(veil))
                    }),
            )
            .child(icon(self.icon, px(self.size * 0.5), foreground));
        if follows {
            button = crate::motion::on_press(
                button
                    .cursor(CursorStyle::PointingHand)
                    .focusable()
                    .tab_stop(true),
                &press_state,
            );
            if let Some(handler) = self.on_click {
                button = button.on_click(move |event, window, cx| handler(event, window, cx));
            }
        }
        button
    }
}
