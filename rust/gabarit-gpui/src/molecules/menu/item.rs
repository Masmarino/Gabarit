use super::card::GMenu;
use super::shortcut::shortcut_label;
use super::{GMenuBuilder, GMenuClose, metrics};
use crate::assets::icon;
use crate::button::ClickHandler;
use crate::relief::GPointer;
use crate::theme::{ActiveTheme, GTextExt, alpha};
use crate::tokens::{opacity, text};
use gpui::{
    Animation, AnimationExt, AnyElement, App, ClickEvent, CursorStyle, ElementId, Hsla,
    InteractiveElement, IntoElement, ParentElement, RenderOnce, Role, SharedString, Styled, Window,
    div, prelude::*, px,
};
use std::rc::Rc;
use std::time::Duration;

#[derive(IntoElement)]
pub struct GMenuItem {
    id: ElementId,
    pub(super) title: SharedString,
    pub(super) icon: Option<&'static str>,
    pub(super) shortcut: Option<&'static str>,
    detail: Option<SharedString>,
    destructive: bool,
    pub(super) checked: Option<bool>,
    pub(super) disabled: bool,
    pub(super) preview: Option<GPointer>,
    pub(super) on_click: Option<ClickHandler>,
    pub(super) submenu: Option<GMenuBuilder>,
}

impl GMenuItem {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        GMenuItem {
            id: id.into(),
            title: title.into(),
            icon: None,
            shortcut: None,
            detail: None,
            destructive: false,
            checked: None,
            disabled: false,
            preview: None,
            on_click: None,
            submenu: None,
        }
    }

    pub fn icon(mut self, name: &'static str) -> Self {
        self.icon = Some(name);
        self
    }

    // The keys are written as GPUI's: `"secondary-c"`, `"cmd-shift-z"`, `"backspace"`.
    pub fn shortcut(mut self, keys: &'static str) -> Self {
        self.shortcut = Some(keys);
        self
    }

    // A short word on the right, before the shortcut (the time left).
    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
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

    pub fn submenu(
        mut self,
        builder: impl Fn(GMenuClose, &mut Window, &mut App) -> GMenu + 'static,
    ) -> Self {
        self.submenu = Some(Rc::new(builder));
        self
    }

    pub(super) fn enabled(&self) -> bool {
        !self.disabled && (self.on_click.is_some() || self.submenu.is_some())
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct RowLook {
    pub(super) lit: bool,
    pub(super) pressed: bool,
    pub(super) tick_column: bool,
    pub(super) icon_column: bool,
}

fn row_ground(item: &GMenuItem, pressed: bool, cx: &App) -> Hsla {
    let colors = cx.theme().colors;
    let dark = cx.theme().is_dark();
    if item.destructive {
        alpha(
            colors.error,
            match (pressed, dark) {
                (true, _) => 0.2,
                (false, true) => 0.16,
                (false, false) => 0.1,
            },
        )
    } else if pressed {
        colors.press
    } else {
        colors.hover
    }
}

pub(super) fn row_element(
    item: &GMenuItem,
    look: RowLook,
    ground: Option<AnyElement>,
    cx: &App,
) -> gpui::Stateful<gpui::Div> {
    let colors = cx.theme().colors;
    let disabled = item.disabled;
    let foreground = if disabled {
        colors.text_discret
    } else if item.destructive {
        colors.error
    } else {
        colors.text_primary
    };
    let icon_color = if item.destructive && !disabled {
        colors.error
    } else {
        colors.text_discret
    };
    let lit = look.lit && !disabled;
    let plain_ground = if lit && ground.is_none() {
        row_ground(item, look.pressed, cx)
    } else {
        alpha(colors.hover, 0.0)
    };
    let column = |width: f32| {
        div()
            .w(px(width))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
    };
    div()
        .id(item.id.clone())
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(metrics::GAP))
        .h(px(metrics::ROW))
        .px(px(metrics::ROW_PADDING))
        .rounded(px(metrics::ROW_RADIUS))
        .bg(plain_ground)
        .children(ground)
        .text_color(foreground)
        .g_text(text::BODY)
        .text_size(px(metrics::TEXT))
        .line_height(px(metrics::TEXT * 1.3))
        .whitespace_nowrap()
        .role(if item.checked.is_some() {
            Role::MenuItemCheckBox
        } else {
            Role::MenuItem
        })
        .aria_label(item.title.clone())
        .when_some(item.checked, |this, checked| this.aria_selected(checked))
        .when_some(item.shortcut, |this, keys| {
            this.aria_keyshortcuts(shortcut_label(keys))
        })
        .when(item.submenu.is_some(), |this| this.aria_expanded(false))
        .when(disabled, |this| this.opacity(0.75))
        .when(look.tick_column, |this| {
            let on = item.checked == Some(true);
            this.child(
                column(metrics::TICK_COLUMN)
                    .opacity(if on { 1. } else { 0. })
                    .child(icon("check", px(13.), foreground)),
            )
        })
        .when(look.icon_column || item.icon.is_some(), |this| {
            this.child(
                column(metrics::ICON_COLUMN).children(
                    item.icon
                        .map(|name| icon(name, px(metrics::ICON), icon_color)),
                ),
            )
        })
        .child(div().flex_1().child(item.title.clone()))
        .when(item.detail.is_some() || item.shortcut.is_some(), |this| {
            this.child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .pl(px(16.))
                    .g_text(text::CALLOUT)
                    .text_size(px(metrics::SHORTCUT))
                    .when_some(item.detail.clone(), |this, detail| {
                        this.child(div().text_color(alpha(foreground, 0.75)).child(detail))
                    })
                    .when_some(item.shortcut, |this, keys| {
                        this.child(
                            div()
                                .text_color(colors.text_discret)
                                .when(disabled, |this| this.opacity(opacity::DISABLED))
                                .child(shortcut_label(keys)),
                        )
                    }),
            )
        })
        .when(item.submenu.is_some(), |this| {
            this.child(
                div()
                    .flex_none()
                    .pl(px(16.))
                    .flex()
                    .items_center()
                    .child(icon("caret-right", px(12.), colors.text_discret)),
            )
        })
}

impl RenderOnce for GMenuItem {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let look = RowLook {
            lit: self.preview.is_some(),
            pressed: self.preview == Some(GPointer::Pressed),
            tick_column: self.checked.is_some(),
            icon_column: self.icon.is_some(),
        };
        let interactive = !self.disabled && self.preview.is_none();
        let handler = self.on_click.clone();
        let (hover, press) = (row_ground(&self, false, cx), row_ground(&self, true, cx));
        let chosen = handler.is_some();
        row_element(&self, look, None, cx).when(interactive, |this| {
            this.when(chosen, |this| this.cursor(CursorStyle::PointingHand))
                .hover(move |style| style.bg(hover))
                .active(move |style| style.bg(press))
                .when_some(handler, |this, handler| {
                    this.on_click(move |event, window, cx| handler(event, window, cx))
                })
        })
    }
}

pub(super) fn light(item: &GMenuItem, on: bool, count: usize, cx: &App) -> AnyElement {
    let (name, duration) = if on {
        ("g-menu-light", metrics::LIGHT_IN)
    } else {
        ("g-menu-unlight", metrics::LIGHT_OUT)
    };
    div()
        .absolute()
        .top(px(0.))
        .left(px(0.))
        .size_full()
        .rounded(px(metrics::ROW_RADIUS))
        .bg(row_ground(item, false, cx))
        .with_animation(
            ElementId::NamedInteger(name.into(), count as u64),
            Animation::new(Duration::from_millis(duration)).with_easing(gpui::ease_in_out),
            move |this, t| this.opacity(if on { t } else { 1. - t }),
        )
        .into_any_element()
}
