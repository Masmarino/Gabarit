use std::rc::Rc;

use gpui::{
    AnyElement, App, Entity, FontWeight, IntoElement, KeyDownEvent, MouseButton, MouseMoveEvent,
    ParentElement, Pixels, Point, RenderOnce, ScrollHandle, SharedString, Styled, Window, div,
    prelude::FluentBuilder as _, prelude::*, px,
};

use crate::atoms::group_label::GGroupLabel;
use crate::divider::GDivider;
use crate::glass::{self, GGlassDensity, GMaterial};
use crate::hover::{GHover as _, GHoverBox as _};
use crate::icon;
use crate::keyboard::GReachable as _;
use crate::text_field::{self, GFieldFrame, GTextInput};
use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::{radius, text};

#[derive(Clone, Debug)]
pub struct GCommand {
    pub id: SharedString,
    pub title: SharedString,
    pub detail: Option<SharedString>,
    pub icon: &'static str,
    pub shortcut: Option<SharedString>,
}

type OnPick = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type OnPoint = Rc<dyn Fn(&SharedString, Point<Pixels>, &mut Window, &mut App)>;
type OnStep = Rc<dyn Fn(isize, &mut Window, &mut App)>;
type OnClose = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct GCommandPalette {
    field: Entity<GTextInput>,
    sections: Vec<(SharedString, Vec<GCommand>)>,
    active: Option<SharedString>,
    scroll: ScrollHandle,
    empty: SharedString,
    escape: SharedString,
    escape_label: SharedString,
    pick: Option<OnPick>,
    point: Option<OnPoint>,
    step: Option<OnStep>,
    close: Option<OnClose>,
}

impl GCommandPalette {
    pub fn new(field: Entity<GTextInput>, scroll: ScrollHandle) -> Self {
        GCommandPalette {
            field,
            sections: Vec::new(),
            active: None,
            scroll,
            empty: SharedString::default(),
            escape: "Esc".into(),
            escape_label: "Close".into(),
            pick: None,
            point: None,
            step: None,
            close: None,
        }
    }

    pub fn section(mut self, title: impl Into<SharedString>, commands: Vec<GCommand>) -> Self {
        self.sections.push((title.into(), commands));
        self
    }

    pub fn active(mut self, active: Option<impl Into<SharedString>>) -> Self {
        self.active = active.map(Into::into);
        self
    }

    pub fn empty(mut self, message: impl Into<SharedString>) -> Self {
        self.empty = message.into();
        self
    }

    pub fn escape(mut self, key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        self.escape = key.into();
        self.escape_label = label.into();
        self
    }

    pub fn on_pick(
        mut self,
        pick: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.pick = Some(Rc::new(pick));
        self
    }

    pub fn on_point(
        mut self,
        point: impl Fn(&SharedString, Point<Pixels>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.point = Some(Rc::new(point));
        self
    }

    pub fn on_step(mut self, step: impl Fn(isize, &mut Window, &mut App) + 'static) -> Self {
        self.step = Some(Rc::new(step));
        self
    }

    pub fn on_close(mut self, close: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.close = Some(Rc::new(close));
        self
    }
}

fn entry(
    command: GCommand,
    chosen: bool,
    pick: Option<OnPick>,
    point: Option<OnPoint>,
    cx: &App,
) -> AnyElement {
    let colors = cx.theme().colors;
    let (id, pointed) = (command.id.clone(), command.id.clone());
    let one_line = |style, color| {
        div()
            .g_text(style)
            .text_color(color)
            .whitespace_nowrap()
            .overflow_hidden()
            .text_ellipsis()
    };
    div()
        .id(command.id)
        .role(gpui::Role::ListItem)
        .aria_label(command.title.clone())
        .aria_selected(chosen)
        .when(
            chosen,
            gpui::StatefulInteractiveElement::aria_active_descendant,
        )
        .relative()
        .flex()
        .items_center()
        .gap(px(10.))
        .px(px(10.))
        .min_h(px(40.))
        .rounded(px(radius::SM))
        .when(chosen, |row| row.bg(colors.row_hover))
        .cursor_pointer()
        .hover_veil(cx)
        .when_some(point, |row, point| {
            row.on_mouse_move(move |event: &MouseMoveEvent, window, cx| {
                point(&pointed, event.position, window, cx)
            })
        })
        .when_some(pick, |row, pick| {
            row.on_click(move |_, window, cx| pick(&id, window, cx))
        })
        .when(chosen, |row| {
            row.child(
                div()
                    .absolute()
                    .left_0()
                    .top(px(8.))
                    .bottom(px(8.))
                    .w(px(2.))
                    .bg(colors.accent),
            )
        })
        .child(div().w(px(20.)).flex().justify_center().child(icon(
            command.icon,
            px(13.),
            if chosen {
                colors.accent
            } else {
                colors.text_secondary
            },
        )))
        .child(
            one_line(text::SUBHEADLINE, colors.text_primary)
                .font_weight(FontWeight::MEDIUM)
                .child(command.title),
        )
        .children(
            command
                .detail
                .map(|detail| one_line(text::FOOTNOTE, colors.text_secondary).child(detail)),
        )
        .child(div().flex_1().min_w(px(8.)))
        .children(command.shortcut.map(|shortcut| {
            div()
                .g_text(text::MONO)
                .text_color(colors.text_discret)
                .child(shortcut)
        }))
        .into_any_element()
}

impl RenderOnce for GCommandPalette {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let nothing = self
            .sections
            .iter()
            .all(|(_, commands)| commands.is_empty());
        let mut rows: Vec<AnyElement> = Vec::new();
        for (title, commands) in self.sections {
            rows.push(
                GGroupLabel::new(title)
                    .inset(10., 10., 2.)
                    .into_any_element(),
            );
            for command in commands {
                let chosen = self.active.as_ref() == Some(&command.id);
                rows.push(entry(
                    command,
                    chosen,
                    self.pick.clone(),
                    self.point.clone(),
                    cx,
                ));
            }
        }
        let results = if nothing {
            div()
                .w_full()
                .p(px(24.))
                .flex()
                .justify_center()
                .g_text(text::SUBHEADLINE)
                .text_color(colors.text_secondary)
                .child(self.empty)
                .into_any_element()
        } else {
            div()
                .id("g-palette-results")
                .max_h(px(420.))
                .overflow_y_scroll()
                .restrict_scroll_to_axis()
                .track_scroll(&self.scroll)
                .p(px(6.))
                .flex()
                .flex_col()
                .gap(px(2.))
                .children(rows)
                .into_any_element()
        };
        let close = self.close;
        let closes = |close: &Option<OnClose>| {
            let close = close.clone();
            move |window: &mut Window, cx: &mut App| {
                if let Some(close) = &close {
                    close(window, cx);
                }
            }
        };
        let (by_word, by_veil, by_key) = (closes(&close), closes(&close), closes(&close));
        let field = div()
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(16.))
            .h(px(52.))
            .focuses(&self.field, cx)
            .child(icon("magnifying-glass", px(15.), colors.text_secondary))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .g_text(text::BODY)
                    .text_color(colors.text_primary)
                    .child(GFieldFrame::new(self.field.clone()).bare()),
            )
            .child(
                div()
                    .id("g-palette-escape")
                    .role(gpui::Role::Button)
                    .aria_label(self.escape_label)
                    .reachable(cx)
                    .g_text(text::MONO)
                    .text_color(colors.text_discret)
                    .cursor_pointer()
                    .hover_dim()
                    .on_click(move |_, window, cx| by_word(window, cx))
                    .child(self.escape),
            );
        let card = glass::panel(GMaterial::content(GGlassDensity::Thick), radius::LG, cx)
            .id("g-palette")
            .w_full()
            .max_w(px(620.))
            .flex()
            .flex_col()
            .overflow_hidden()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(field)
            .child(GDivider::horizontal())
            .child(results);
        let step = self.step;
        let steps = |by: isize| {
            let step = step.clone();
            move |window: &mut Window, cx: &mut App| {
                if let Some(step) = &step {
                    step(by, window, cx);
                }
                cx.stop_propagation();
            }
        };
        let (down, up, key_down, key_up) = (steps(1), steps(-1), steps(1), steps(-1));
        div()
            .id("g-palette-veil")
            .absolute()
            .inset_0()
            // The field binds the arrows to its own actions: they are taken before it.
            .capture_action(move |_: &text_field::Down, window, cx| down(window, cx))
            .capture_action(move |_: &text_field::Up, window, cx| up(window, cx))
            .capture_key_down(move |event: &KeyDownEvent, window, cx| {
                match event.keystroke.key.as_str() {
                    "escape" => {
                        by_key(window, cx);
                        cx.stop_propagation();
                    }
                    "down" => key_down(window, cx),
                    "up" => key_up(window, cx),
                    _ => {}
                }
            })
            .child(crate::ground::sheet_veil(
                "g-palette-ground".into(),
                false,
                window,
                cx,
            ))
            .on_mouse_down(MouseButton::Left, move |_, window, cx| by_veil(window, cx))
            .flex()
            .justify_center()
            .items_start()
            .px(px(16.))
            .pt(px(72.))
            .child(card)
    }
}
