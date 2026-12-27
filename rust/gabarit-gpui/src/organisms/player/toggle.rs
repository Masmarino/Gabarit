use crate::assets::icon;
use crate::button::ClickHandler;
use crate::hover::GHover;
use crate::keyboard::GReachable;
use crate::theme::{GTextExt, white};
use crate::tokens::text;
use crate::tooltip::GTooltip;
use gpui::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, Hsla, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, Styled, Toggled, Window, div, prelude::*, px,
};
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Switch,
    Button,
    Opens(bool),
}

#[derive(IntoElement)]
pub struct GPlayerToggle {
    id: ElementId,
    icon: &'static str,
    label: SharedString,
    on: bool,
    kind: Kind,
    lit: Option<Hsla>,
    note: Option<SharedString>,
    probe: Option<AnyElement>,
    click: Option<ClickHandler>,
}

impl GPlayerToggle {
    pub fn new(
        id: impl Into<ElementId>,
        icon: &'static str,
        label: impl Into<SharedString>,
        on: bool,
    ) -> Self {
        GPlayerToggle {
            id: id.into(),
            icon,
            label: label.into(),
            on,
            kind: Kind::Switch,
            lit: None,
            note: None,
            probe: None,
            click: None,
        }
    }

    pub fn action(mut self, lit: Option<Hsla>) -> Self {
        self.kind = Kind::Button;
        self.lit = lit;
        self
    }

    pub fn opens(mut self, open: bool, note: Option<impl Into<SharedString>>) -> Self {
        self.kind = Kind::Opens(open);
        self.note = note.map(Into::into);
        self
    }

    pub fn probe(mut self, probe: impl IntoElement) -> Self {
        self.probe = Some(probe.into_any_element());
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

impl RenderOnce for GPlayerToggle {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let on = self.on;
        let ink = self.lit.unwrap_or(if on { white(1.) } else { white(0.6) });
        let label = self.label.clone();
        div()
            .id(self.id)
            .relative()
            .aria_label(self.label)
            .map(|button| match self.kind {
                Kind::Switch => button
                    .role(Role::Switch)
                    .aria_toggled(if on { Toggled::True } else { Toggled::False })
                    .w(px(40.))
                    .h(px(34.))
                    .justify_center(),
                Kind::Button => button
                    .role(Role::Button)
                    .size(px(36.))
                    .justify_center()
                    .tooltip(move |_, cx| cx.new(|_| GTooltip::new(label.clone())).into()),
                Kind::Opens(open) => button
                    .role(Role::Button)
                    .aria_expanded(open)
                    .gap(px(5.))
                    .px(px(10.))
                    .h(px(34.)),
            })
            .reachable(cx)
            .flex()
            .items_center()
            .rounded(px(9.))
            .when(on, |button| button.bg(white(0.22)))
            .hover_veil_of(white(0.12))
            .cursor_pointer()
            .when_some(self.click, |button, click| {
                button.on_click(move |event, window, cx| click(event, window, cx))
            })
            .children(self.probe)
            .child(icon(
                self.icon,
                px(match self.kind {
                    Kind::Switch => 17.,
                    Kind::Button => 18.,
                    Kind::Opens(_) => 15.,
                }),
                ink,
            ))
            .children(self.note.map(|note| {
                div()
                    .g_text(text::CAPTION)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(white(1.))
                    .child(note)
            }))
    }
}

#[derive(IntoElement)]
pub struct GPlayerNote {
    icon: Option<(&'static str, Hsla)>,
    note: SharedString,
}

impl GPlayerNote {
    pub fn new(note: impl Into<SharedString>) -> Self {
        GPlayerNote {
            icon: None,
            note: note.into(),
        }
    }

    pub fn lit(mut self, icon: &'static str, color: impl Into<Hsla>) -> Self {
        self.icon = Some((icon, color.into()));
        self
    }
}

impl RenderOnce for GPlayerNote {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let line = div().flex().justify_center();
        match self.icon {
            None => line
                .g_text(text::CAPTION)
                .text_color(white(0.6))
                .child(self.note),
            Some((name, color)) => line
                .items_center()
                .gap(px(5.))
                .g_text(text::FOOTNOTE)
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(color)
                .child(icon(name, px(12.), color))
                .child(self.note),
        }
    }
}
