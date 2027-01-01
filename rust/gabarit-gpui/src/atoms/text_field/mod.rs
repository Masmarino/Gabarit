mod actions;
mod caret;
mod editing;
mod element;
mod field;
mod ime;
mod layout;
mod marks;
mod movement;
mod pointer;
mod shaping;
mod words;

use crate::presentation::{GPresentation, Presented};
use crate::theme::GTextExt;
use crate::tokens::text;
use gpui::{
    App, Bounds, Context, CursorStyle, EventEmitter, FocusHandle, Focusable, Hsla, IntoElement,
    MouseButton, ParentElement, Pixels, Point, Render, SharedString, Styled, Task, Window, div,
    prelude::*, px,
};
use std::ops::Range;
use std::rc::Rc;
use std::time::Duration;

use actions::CONTEXT;
pub use actions::*;
use element::GTextElement;
pub use field::{GFieldFrame, GTextField};
use layout::TextLayout;
use pointer::Hot;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GTextInputEvent {
    Changed,
    Submitted,
}

pub struct GTextInput {
    focus_handle: FocusHandle,
    content: String,
    placeholder: SharedString,
    placeholder_ink: Option<Hsla>,
    label: SharedString,
    selected_range: Range<usize>,
    selection_reversed: bool,
    marked_range: Option<Range<usize>>,
    multi_line: bool,
    submit_on_enter: bool,
    min_rows: usize,
    max_rows: usize,
    disabled: bool,
    goal_x: Option<Pixels>,
    is_selecting: bool,
    layout: Option<TextLayout>,
    scroll: Point<Pixels>,
    followed: Option<(usize, usize)>,
    overflow: Pixels,
    caret_visible: bool,
    blink: Option<Task<()>>,
    presenter: Option<Presenter>,
    presented: Option<Rc<Presented>>,
    hot: Vec<(Bounds<Pixels>, Hot)>,
}

type Presenter = Rc<dyn Fn(&str, &App) -> GPresentation>;

impl GTextInput {
    pub fn new(cx: &mut Context<Self>) -> Self {
        GTextInput {
            focus_handle: cx.focus_handle(),
            content: String::new(),
            placeholder: SharedString::default(),
            placeholder_ink: None,
            label: SharedString::default(),
            selected_range: 0..0,
            selection_reversed: false,
            marked_range: None,
            multi_line: false,
            submit_on_enter: false,
            min_rows: 1,
            max_rows: 1,
            disabled: false,
            goal_x: None,
            is_selecting: false,
            layout: None,
            scroll: Point::default(),
            followed: None,
            overflow: px(0.),
            caret_visible: true,
            blink: None,
            presenter: None,
            presented: None,
            hot: Vec::new(),
        }
    }

    pub fn presenter(mut self, presenter: impl Fn(&str, &App) -> GPresentation + 'static) -> Self {
        self.presenter = Some(Rc::new(presenter));
        self.presented = None;
        self
    }

    fn view(&mut self, cx: &App) -> Option<Rc<Presented>> {
        let presenter = self.presenter.clone()?;
        if self.content.is_empty() {
            return None;
        }
        if let Some(presented) = &self.presented
            && presented.source == self.content
        {
            return Some(presented.clone());
        }
        let presented = Rc::new(Presented::new(&self.content, presenter(&self.content, cx)));
        self.presented = Some(presented.clone());
        Some(presented)
    }

    fn current(&self) -> Option<&Presented> {
        self.presented
            .as_deref()
            .filter(|presented| presented.source == self.content && !self.content.is_empty())
    }

    pub fn multi_line(mut self, min_rows: usize, max_rows: usize) -> Self {
        self.multi_line = true;
        self.min_rows = min_rows.max(1);
        self.max_rows = max_rows.max(self.min_rows);
        self
    }

    pub fn submit_on_enter(mut self) -> Self {
        self.submit_on_enter = true;
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// What it says while empty, learnt once it is already there.
    pub fn set_placeholder(
        &mut self,
        placeholder: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) {
        let placeholder = placeholder.into();
        if self.placeholder != placeholder {
            self.placeholder = placeholder;
            cx.notify();
        }
    }

    /// On a ground of its own, where the theme's quiet ink would not be read.
    pub(crate) fn set_placeholder_ink(&mut self, ink: Hsla) {
        self.placeholder_ink = Some(ink);
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn with_text(mut self, text: impl Into<String>) -> Self {
        self.content = text.into();
        self.selected_range = self.content.len()..self.content.len();
        self
    }

    pub fn text(&self) -> &str {
        &self.content
    }

    pub fn selection(&self) -> Range<usize> {
        self.selected_range.clone()
    }

    pub fn set_text(&mut self, text: impl Into<String>, cx: &mut Context<Self>) {
        self.content = text.into();
        self.selected_range = self.content.len()..self.content.len();
        self.marked_range = None;
        cx.emit(GTextInputEvent::Changed);
        cx.notify();
    }

    pub fn set_disabled(&mut self, disabled: bool, cx: &mut Context<Self>) {
        self.disabled = disabled;
        cx.notify();
    }

    pub fn is_disabled(&self) -> bool {
        self.disabled
    }

    fn cursor_offset(&self) -> usize {
        if self.selection_reversed {
            self.selected_range.start
        } else {
            self.selected_range.end
        }
    }

    pub fn scrolled(&self) -> Pixels {
        -self.scroll.y
    }

    fn restart_blink(&mut self, cx: &mut Context<Self>) {
        self.caret_visible = true;
        self.blink = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(530))
                    .await;
                let alive = this.update(cx, |this, cx| {
                    this.caret_visible = !this.caret_visible;
                    cx.notify();
                });
                if alive.is_err() {
                    break;
                }
            }
        }));
    }
}

impl EventEmitter<GTextInputEvent> for GTextInput {}

impl Focusable for GTextInput {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for GTextInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.presenter.is_some() {
            self.presented = None;
            self.view(cx);
        }
        let focused = self.focus_handle.is_focused(window);
        if focused && self.blink.is_none() {
            self.restart_blink(cx);
        } else if !focused && self.blink.is_some() {
            self.blink = None;
        }
        div()
            .id("g-text-input")
            .key_context(CONTEXT)
            .track_focus(&self.focus_handle)
            .tab_stop(!self.disabled)
            .when(!self.disabled, |this| this.cursor(CursorStyle::IBeam))
            .on_action(cx.listener(Self::backspace))
            .on_action(cx.listener(Self::delete))
            .on_action(cx.listener(Self::delete_word_left))
            .on_action(cx.listener(Self::left))
            .on_action(cx.listener(Self::right))
            .on_action(cx.listener(Self::up))
            .on_action(cx.listener(Self::down))
            .on_action(cx.listener(Self::word_left))
            .on_action(cx.listener(Self::word_right))
            .on_action(cx.listener(Self::select_left))
            .on_action(cx.listener(Self::select_right))
            .on_action(cx.listener(Self::select_up))
            .on_action(cx.listener(Self::select_down))
            .on_action(cx.listener(Self::select_word_left))
            .on_action(cx.listener(Self::select_word_right))
            .on_action(cx.listener(Self::select_all))
            .on_action(cx.listener(Self::home))
            .on_action(cx.listener(Self::end))
            .on_action(cx.listener(Self::select_home))
            .on_action(cx.listener(Self::select_end))
            .on_action(cx.listener(Self::enter))
            .on_action(cx.listener(Self::newline))
            .on_action(cx.listener(Self::show_character_palette))
            .on_action(cx.listener(Self::paste))
            .on_action(cx.listener(Self::cut))
            .on_action(cx.listener(Self::copy))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .on_scroll(cx.listener(Self::on_scroll))
            .w_full()
            .g_text(text::BODY)
            .child(GTextElement { input: cx.entity() })
    }
}
