use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    App, ClickEvent, ElementId, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString,
    Styled, Window, div, prelude::*, px,
};

use super::ClickHandler;
use crate::assets::icon;
use crate::hover::GPurpose;
use crate::relief::GPointer;
use crate::theme::GTextExt;
use crate::tokens::{radius, text};

const GROUP: &str = "g-button-purpose";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum GButtonVariant {
    Primary,
    #[default]
    Secondary,
    Ghost,
    Danger,
    GlassProminent,
}

#[derive(IntoElement)]
pub struct GButton {
    pub(super) id: ElementId,
    pub(super) label: SharedString,
    pub(super) variant: GButtonVariant,
    pub(super) compact: bool,
    pub(super) destructive: bool,
    pub(super) disabled: bool,
    pub(super) full_width: bool,
    plain: bool,
    confirms: bool,
    pub(super) icon: Option<&'static str>,
    pub(super) preview: Option<GPointer>,
    pub(super) on_click: Option<ClickHandler>,
}

impl GButton {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        GButton {
            id: id.into(),
            label: label.into(),
            variant: GButtonVariant::Secondary,
            compact: true,
            destructive: false,
            disabled: false,
            full_width: false,
            plain: false,
            confirms: false,
            icon: None,
            preview: None,
            on_click: None,
        }
    }

    pub fn variant(mut self, variant: GButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn primary(self) -> Self {
        self.variant(GButtonVariant::Primary)
    }

    pub fn ghost(self) -> Self {
        self.variant(GButtonVariant::Ghost)
    }

    pub fn danger(self) -> Self {
        self.variant(GButtonVariant::Danger)
    }

    pub fn glass_prominent(self) -> Self {
        self.variant(GButtonVariant::GlassProminent)
    }

    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }

    /// A secondary button without its glass.
    pub fn plain(mut self) -> Self {
        self.plain = true;
        self
    }

    pub(crate) fn bordered(mut self) -> Self {
        self.plain = false;
        self
    }

    pub fn confirms(mut self) -> Self {
        self.confirms = true;
        self
    }

    pub fn regular(mut self) -> Self {
        self.compact = false;
        self
    }

    pub fn full_width(mut self) -> Self {
        self.full_width = true;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn icon(mut self, name: &'static str) -> Self {
        self.icon = Some(name);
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

    fn purpose(&self) -> Option<GPurpose> {
        match self.variant {
            _ if self.disabled => None,
            GButtonVariant::Danger => None,
            _ if self.destructive => Some(GPurpose::Remove),
            GButtonVariant::Primary | GButtonVariant::GlassProminent => Some(GPurpose::Confirm),
            _ => self.confirms.then_some(GPurpose::Confirm),
        }
    }
}

impl RenderOnce for GButton {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.plain && self.variant == GButtonVariant::Secondary {
            self.variant = GButtonVariant::Ghost;
        }
        let shown = self.preview == Some(GPointer::Hover);
        let cover = self.purpose().map(|purpose| {
            let (cover, ink) = purpose.cover(GROUP, px(radius::PILL), shown, cx);
            cover
                .justify_center()
                .gap(px(6.))
                .g_text(text::BODY)
                .font_weight(FontWeight::SEMIBOLD)
                .when_some(self.icon, |this, name| this.child(icon(name, px(14.), ink)))
                .child(gpui::Text::new_inaccessible(self.label.clone()))
        });
        // Its own scope of identifiers: the fade state is kept under a name every button shares.
        let scope = ElementId::NamedChild(Arc::new(self.id.clone()), "scope".into());
        div()
            .id(scope)
            .group(GROUP)
            .relative()
            .flex()
            .flex_none()
            .when(self.full_width, |this| this.w_full())
            .child(self.draw(window, cx))
            .children(cover)
    }
}
