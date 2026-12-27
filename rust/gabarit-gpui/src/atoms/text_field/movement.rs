use super::GTextInput;
use super::actions::{
    Down, End, Home, Left, Right, SelectAll, SelectDown, SelectEnd, SelectHome, SelectLeft,
    SelectRight, SelectUp, SelectWordLeft, SelectWordRight, Up, WordLeft, WordRight,
};
use super::words::{next_grapheme, next_word, previous_grapheme, previous_word};
use gpui::{App, Context, Window, point, px};
use std::ops::Range;

impl GTextInput {
    pub(super) fn shown_step(
        &mut self,
        from: usize,
        step: fn(&str, usize) -> usize,
        cx: &App,
    ) -> usize {
        let view = self.view(cx);
        match view {
            Some(view) => view.to_source(step(&view.text, view.to_shown(from))),
            None => step(&self.content, from),
        }
    }

    pub(super) fn settle(&mut self, offset: usize, cx: &App) -> usize {
        match self.view(cx) {
            Some(view) => view.to_source(view.to_shown(offset)),
            None => offset,
        }
    }

    pub(super) fn line_bounds(&self, offset: usize) -> Range<usize> {
        let start = self.content[..offset]
            .rfind('\n')
            .map_or(0, |index| index + 1);
        let end = self.content[offset..]
            .find('\n')
            .map_or(self.content.len(), |index| offset + index);
        start..end
    }

    pub(super) fn vertical(&mut self, rows: f32, cx: &App) -> usize {
        let cursor = self.cursor_offset();
        let view = self.view(cx);
        let Some(layout) = self.layout.as_ref() else {
            return cursor;
        };
        let shown = view.as_ref().map_or(cursor, |view| view.to_shown(cursor));
        let position = layout.position(shown);
        let x = *self.goal_x.get_or_insert(position.x);
        let (_, height) = layout.row_at(position.y + px(0.5));
        let y = if rows < 0. {
            position.y - px(1.)
        } else {
            position.y + height + px(1.)
        };
        if y < px(0.) {
            0
        } else if y >= layout.height() {
            self.content.len()
        } else {
            let offset = layout.offset(point(x, y));
            view.map_or(offset, |view| view.to_source(offset))
        }
    }

    pub(super) fn move_to(&mut self, offset: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.selected_range = offset..offset;
        self.selection_reversed = false;
        self.selection_changed(window, cx);
    }

    pub(super) fn select_to(&mut self, offset: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.selection_reversed {
            self.selected_range.start = offset
        } else {
            self.selected_range.end = offset
        }
        if self.selected_range.end < self.selected_range.start {
            self.selection_reversed = !self.selection_reversed;
            self.selected_range = self.selected_range.end..self.selected_range.start;
        }
        self.selection_changed(window, cx);
    }

    pub(super) fn selection_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        window.notify_text_selection_changed(&self.focus_handle);
        self.restart_blink(cx);
        cx.notify();
    }

    pub(super) fn left(&mut self, _: &Left, window: &mut Window, cx: &mut Context<Self>) {
        self.goal_x = None;
        if self.selected_range.is_empty() {
            let offset = self.shown_step(self.cursor_offset(), previous_grapheme, cx);
            self.move_to(offset, window, cx);
        } else {
            self.move_to(self.selected_range.start, window, cx)
        }
    }

    pub(super) fn right(&mut self, _: &Right, window: &mut Window, cx: &mut Context<Self>) {
        self.goal_x = None;
        if self.selected_range.is_empty() {
            let offset = self.shown_step(self.selected_range.end, next_grapheme, cx);
            self.move_to(offset, window, cx);
        } else {
            self.move_to(self.selected_range.end, window, cx)
        }
    }

    pub(super) fn up(&mut self, _: &Up, window: &mut Window, cx: &mut Context<Self>) {
        let offset = self.vertical(-1., cx);
        self.move_to(offset, window, cx);
    }

    pub(super) fn down(&mut self, _: &Down, window: &mut Window, cx: &mut Context<Self>) {
        let offset = self.vertical(1., cx);
        self.move_to(offset, window, cx);
    }

    pub(super) fn word_left(&mut self, _: &WordLeft, window: &mut Window, cx: &mut Context<Self>) {
        self.goal_x = None;
        let offset = self.shown_step(self.cursor_offset(), previous_word, cx);
        self.move_to(offset, window, cx);
    }

    pub(super) fn word_right(
        &mut self,
        _: &WordRight,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.goal_x = None;
        let offset = self.shown_step(self.cursor_offset(), next_word, cx);
        self.move_to(offset, window, cx);
    }

    pub(super) fn select_left(
        &mut self,
        _: &SelectLeft,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.goal_x = None;
        let offset = self.shown_step(self.cursor_offset(), previous_grapheme, cx);
        self.select_to(offset, window, cx);
    }

    pub(super) fn select_right(
        &mut self,
        _: &SelectRight,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.goal_x = None;
        let offset = self.shown_step(self.cursor_offset(), next_grapheme, cx);
        self.select_to(offset, window, cx);
    }

    pub(super) fn select_up(&mut self, _: &SelectUp, window: &mut Window, cx: &mut Context<Self>) {
        let offset = self.vertical(-1., cx);
        self.select_to(offset, window, cx);
    }

    pub(super) fn select_down(
        &mut self,
        _: &SelectDown,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let offset = self.vertical(1., cx);
        self.select_to(offset, window, cx);
    }

    pub(super) fn select_word_left(
        &mut self,
        _: &SelectWordLeft,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let offset = self.shown_step(self.cursor_offset(), previous_word, cx);
        self.select_to(offset, window, cx);
    }

    pub(super) fn select_word_right(
        &mut self,
        _: &SelectWordRight,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let offset = self.shown_step(self.cursor_offset(), next_word, cx);
        self.select_to(offset, window, cx);
    }

    pub(super) fn select_all(
        &mut self,
        _: &SelectAll,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.move_to(0, window, cx);
        self.select_to(self.content.len(), window, cx)
    }

    pub(super) fn home(&mut self, _: &Home, window: &mut Window, cx: &mut Context<Self>) {
        self.goal_x = None;
        let start = self.line_bounds(self.cursor_offset()).start;
        let start = self.settle(start, cx);
        self.move_to(start, window, cx);
    }

    pub(super) fn end(&mut self, _: &End, window: &mut Window, cx: &mut Context<Self>) {
        self.goal_x = None;
        let end = self.line_bounds(self.cursor_offset()).end;
        let end = self.settle(end, cx);
        self.move_to(end, window, cx);
    }

    pub(super) fn select_home(
        &mut self,
        _: &SelectHome,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let start = self.line_bounds(self.cursor_offset()).start;
        let start = self.settle(start, cx);
        self.select_to(start, window, cx);
    }

    pub(super) fn select_end(
        &mut self,
        _: &SelectEnd,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let end = self.line_bounds(self.cursor_offset()).end;
        let end = self.settle(end, cx);
        self.select_to(end, window, cx);
    }
}
