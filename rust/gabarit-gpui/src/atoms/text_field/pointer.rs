use super::GTextInput;
use super::words::{next_grapheme, next_word, previous_word};
use gpui::{
    App, Context, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, ScrollEvent,
    SharedString, Window, px,
};
use std::ops::Range;

#[derive(Clone, Debug)]
pub(super) enum Hot {
    Link(SharedString),
    Toggle(Range<usize>, SharedString),
}

impl GTextInput {
    pub(super) fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.disabled {
            return;
        }
        if !event.modifiers.shift
            && event.click_count == 1
            && let Some((_, hot)) = self
                .hot
                .iter()
                .find(|(bounds, _)| bounds.contains(&event.position))
                .cloned()
        {
            match hot {
                Hot::Link(url) => cx.open_url(&url),
                Hot::Toggle(range, text) => self.edit_in_place(range, &text, cx),
            }
            return;
        }
        self.is_selecting = true;
        self.goal_x = None;
        window.focus(&self.focus_handle, cx);
        let offset = self.offset_for_point(event.position, cx);
        if event.modifiers.shift {
            self.select_to(offset, window, cx);
        } else if event.click_count == 2 {
            let next = self.shown_step(offset, next_grapheme, cx);
            let start = self.shown_step(next, previous_word, cx);
            let end = self.shown_step(start, next_word, cx);
            self.move_to(start, window, cx);
            self.select_to(end, window, cx);
        } else if event.click_count >= 3 {
            let line = self.line_bounds(offset);
            let (start, end) = (self.settle(line.start, cx), self.settle(line.end, cx));
            self.move_to(start, window, cx);
            self.select_to(end, window, cx);
        } else {
            self.move_to(offset, window, cx)
        }
    }

    pub(super) fn on_mouse_up(
        &mut self,
        _: &MouseUpEvent,
        _window: &mut Window,
        _: &mut Context<Self>,
    ) {
        self.is_selecting = false;
    }

    pub(super) fn on_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.is_selecting {
            let offset = self.offset_for_point(event.position, cx);
            self.select_to(offset, window, cx);
        }
    }

    pub(super) fn on_scroll(
        &mut self,
        event: &ScrollEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.multi_line || self.overflow <= px(0.) {
            return;
        }
        let line_height = self
            .layout
            .as_ref()
            .map_or(px(20.), |layout| layout.line_height);
        let scrolled = (self.scroll.y + event.delta.pixel_delta(line_height).y)
            .min(px(0.))
            .max(-self.overflow);
        if scrolled == self.scroll.y {
            return;
        }
        self.scroll.y = scrolled;
        cx.stop_propagation();
        cx.notify();
    }

    pub(super) fn offset_for_point(&mut self, position: Point<Pixels>, cx: &App) -> usize {
        let view = self.view(cx);
        let Some(layout) = self.layout.as_ref() else {
            return self.content.len();
        };
        let shown = view
            .as_ref()
            .map_or(self.content.as_str(), |view| view.text.as_str());
        if layout.text != shown {
            return self.content.len();
        }
        let offset = layout.offset(position - layout.origin);
        view.map_or(offset, |view| view.to_source(offset))
    }
}
