use std::rc::Rc;

use gpui::{
    App, CursorStyle, ElementId, IntoElement, ParentElement, RenderOnce, Role, SharedString,
    Styled, Toggled, Window, div, prelude::*, px,
};

use crate::assets::icon;
use crate::atoms::switch::ChangeHandler;
use crate::motion;
use crate::relief::{GPointer, Live};
use crate::theme::{ActiveTheme, GTextExt, alpha};
use crate::tokens::{opacity, radius, text};

#[derive(IntoElement)]
pub struct GCheckbox {
    id: ElementId,
    title: SharedString,
    checked: bool,
    disabled: bool,
    preview: Option<GPointer>,
    on_change: Option<ChangeHandler<bool>>,
}

impl GCheckbox {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>, checked: bool) -> Self {
        GCheckbox {
            id: id.into(),
            title: title.into(),
            checked,
            disabled: false,
            preview: None,
            on_change: None,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn preview(mut self, preview: Option<GPointer>) -> Self {
        self.preview = preview;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |value, window, cx| {
            handler(&value, window, cx)
        }));
        self
    }
}

impl RenderOnce for GCheckbox {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let live = Live::new("g-checkbox", self.preview, !self.disabled);
        let checked = self.checked;
        let group = SharedString::new_static(live.group);
        let rest_rim = if checked {
            colors.accent
        } else {
            alpha(colors.border, 0.6)
        };
        let mut box_ = div()
            .id("g-check-box")
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(16.))
            .rounded(px(radius::MD))
            .border_1()
            .border_color(if live.hovered() && !checked {
                colors.border
            } else {
                rest_rim
            });
        if live.follows() && !checked {
            let border = colors.border;
            box_ = box_.group_hover(group, move |style| style.border_color(border));
        }
        let mut row = div()
            .id(self.id.clone())
            .group("g-checkbox")
            .flex()
            .items_center()
            .gap(px(8.))
            .role(Role::CheckBox)
            .aria_label(self.title.clone())
            .aria_toggled(if checked {
                Toggled::True
            } else {
                Toggled::False
            })
            .when(self.disabled, |this| this.opacity(opacity::DISABLED));
        if live.follows() {
            row = row
                .cursor(CursorStyle::PointingHand)
                .focusable()
                .tab_stop(true);
            if let Some(handler) = self.on_change.clone() {
                row = row.on_click(move |_, window, cx| handler(!checked, window, cx));
            }
        }
        let (empty, full) = (colors.background, colors.accent);
        let mark = cx.theme().on_accent().unwrap_or(gpui::white());
        let box_ = motion::spring_to(
            box_,
            "g-check-pop",
            motion::BOUNCY,
            checked,
            cx,
            move |box_, phase: gpui::AnimationPhase| {
                let scale = phase.0.max(0.);
                box_.bg(crate::theme::mix(empty, full, phase.0.clamp(0., 1.)))
                    .when(scale > 0.02, |this| {
                        this.child(icon("check", px(11.), mark).with_transformation(
                            gpui::Transformation::scale(gpui::size(scale, scale)),
                        ))
                    })
            },
        );
        row.child(box_).child(
            div()
                .g_text(text::BODY)
                .text_color(colors.text_primary)
                .child(self.title),
        )
    }
}
