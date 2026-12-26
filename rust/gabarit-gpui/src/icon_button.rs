//! The icon button (5.2): the actions of a bar, of a row, of a bubble. No border, a veil with slightly rounded corners
//! under the pointer, never a circle; green under the pointer when it confirms (a check), red when it removes (the
//! trash). A window's cross is a [`crate::GCloseButton`].

use std::rc::Rc;

use gpui::{
    App, ClickEvent, CursorStyle, ElementId, Hsla, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, Styled, Window, div, prelude::*, px,
};

use crate::assets::icon;
use crate::button::{ClickHandler, TooltipText};
use crate::glass::{controls_material, glass_on};
use crate::hover::{GHoverBox, GPurpose};
use crate::keyboard::GReachable;
use crate::relief::GPointer;
use crate::theme::{ActiveTheme, alpha, mix, white};
use crate::tokens::opacity;

const GROUP: &str = "g-icon-button";

/// `GIconButton::new("mute", "microphone", "Mute").on_click(…)`; an action of a row or of a bar, 30 points with its name
/// in a tooltip: [`GIconButton::action`].
#[derive(IntoElement)]
pub struct GIconButton {
    id: ElementId,
    icon: &'static str,
    label: SharedString,
    size: f32,
    on_frame: bool,
    filled: Option<(Hsla, Hsla)>,
    glass: bool,
    lit: bool,
    scale: f32,
    toggled: Option<bool>,
    disabled: bool,
    destructive: bool,
    tooltip: bool,
    preview: Option<GPointer>,
    on_click: Option<ClickHandler>,
}

impl GIconButton {
    /// `label`: its name, for a screen reader (and the tooltip).
    pub fn new(
        id: impl Into<ElementId>,
        icon: &'static str,
        label: impl Into<SharedString>,
    ) -> Self {
        GIconButton {
            id: id.into(),
            icon,
            label: label.into(),
            size: 32.,
            on_frame: false,
            filled: None,
            glass: false,
            lit: false,
            scale: 1.,
            toggled: None,
            disabled: false,
            destructive: false,
            tooltip: false,
            preview: None,
            on_click: None,
        }
    }

    /// An action of a row or of a bar: 30 points, its name in a tooltip.
    pub fn action(
        id: impl Into<ElementId>,
        icon: &'static str,
        label: impl Into<SharedString>,
    ) -> Self {
        Self::new(id, icon, label).size(30.).tooltip()
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Drawn at a scale (a popover that zooms, `zoom`).
    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }

    /// On the ground, in its ink (a window's header, the rail).
    pub fn on_frame(mut self) -> Self {
        self.on_frame = true;
        self
    }

    /// A solid ground, and the icon's colour on it.
    pub fn filled(mut self, ground: Hsla, ink: Hsla) -> Self {
        self.filled = Some((ground, ink));
        self
    }

    /// The bordered glass of a message bar, the same as its field.
    pub fn glass(mut self) -> Self {
        self.glass = true;
        self
    }

    /// What it opens is open, or what it sets is set: on a veil of the accent.
    pub fn lit(mut self, lit: bool) -> Self {
        self.lit = lit;
        self
    }

    /// A switch, on or off (told to a screen reader).
    pub fn toggled(mut self, on: bool) -> Self {
        self.toggled = Some(on);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// What removes: its icon in red (the trash is, without being told).
    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }

    /// Shows its name under the pointer.
    pub fn tooltip(mut self) -> Self {
        self.tooltip = true;
        self
    }

    /// Drawn hovered whatever the pointer does (a gallery).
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

    fn removes(&self) -> bool {
        self.destructive || (self.icon == "trash" && self.filled.is_none())
    }

    fn purpose(&self) -> Option<GPurpose> {
        if self.disabled {
            None
        } else if self.removes() {
            Some(GPurpose::Remove)
        } else {
            matches!(self.icon, "check" | "check-circle").then_some(GPurpose::Confirm)
        }
    }
}

impl RenderOnce for GIconButton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let (colors, frame) = (theme.colors, theme.bars);
        let (ground, ink, hover) = match (self.filled, self.on_frame) {
            (Some((ground, ink)), _) => (ground, ink, mix(ground, white(1.0), 0.12)),
            (None, on_frame) => {
                let (hover, rest) = if on_frame {
                    (frame.hover, frame.text_secondary)
                } else {
                    (colors.hover, colors.text_secondary)
                };
                if self.lit {
                    (alpha(colors.accent, 0.2), colors.accent_text, hover)
                } else {
                    (alpha(hover, 0.0), rest, hover)
                }
            }
        };
        let ink = if self.removes() {
            colors.error_text
        } else {
            ink
        };
        let purpose = self.purpose();
        let scale = self.scale;
        // The other buttons' corners; a little larger for a call's.
        let radius = px((self.size * 0.27).min(if self.size > 40. { 12. } else { 8. }) * scale);
        let drawn = px((self.size * 0.5).min(18.) * scale);
        let active = !self.disabled;
        let shown = self.preview == Some(GPointer::Hover);
        let glass = self.glass;
        // The hover's veil lies over the glass: a ground under it would not show.
        let base = if glass {
            glass_on(div(), controls_material(cx), radius, cx)
                .text_color(colors.ink)
                .relative()
                .hovered_box(radius, cx)
        } else {
            div()
        };
        let cover = purpose.map(|purpose| {
            let (cover, ink) = purpose.cover(GROUP, radius, shown, cx);
            cover.justify_center().child(icon(self.icon, drawn, ink))
        });
        let tooltip = self.tooltip.then(|| self.label.clone());
        base.when(!glass, |this| this.group(GROUP))
            .id(self.id)
            .relative()
            .role(if self.toggled.is_some() {
                Role::Switch
            } else {
                Role::Button
            })
            .aria_label(self.label)
            .when_some(self.toggled, |this, on| {
                this.aria_toggled(if on {
                    gpui::Toggled::True
                } else {
                    gpui::Toggled::False
                })
            })
            .when(self.toggled.is_none() && self.lit, |this| {
                this.aria_toggled(gpui::Toggled::True)
            })
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(self.size * scale))
            .rounded(radius)
            .bg(if shown && !glass { hover } else { ground })
            .when(active, |this| {
                this.cursor(CursorStyle::PointingHand)
                    .when(!glass, |this| this.hover(move |style| style.bg(hover)))
                    .active(|style| style.opacity(0.75))
            })
            .when(!active, |this| this.opacity(opacity::DISABLED))
            .when_some(tooltip, |this, name| this.tooltip_text(name))
            // Reached by the keyboard when it acts itself (in a `GMenuButton`, the menu takes the click).
            .when(active && self.on_click.is_some(), |this| this.reachable(cx))
            .when_some(self.on_click.filter(|_| active), |this, handler| {
                this.on_click(move |event, window, cx| handler(event, window, cx))
            })
            .child(icon(self.icon, drawn, ink))
            .children(cover)
    }
}
