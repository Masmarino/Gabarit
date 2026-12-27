use super::actions::{
    Backspace, Copy, Cut, Delete, DeleteWordLeft, Enter, Newline, Paste, ShowCharacterPalette,
};
use super::words::{next_grapheme, previous_grapheme, previous_word};
use super::{GTextInput, GTextInputEvent};
use gpui::{ClipboardItem, Context, EntityInputHandler, Window};
use std::ops::Range;

impl GTextInput {
    pub(super) fn backspace(&mut self, _: &Backspace, window: &mut Window, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        if self.selected_range.is_empty() {
            let cursor = self.cursor_offset();
            if let Some(view) = self.view(cx) {
                let range = match view.lead_before(cursor) {
                    Some(lead) => Some(lead),
                    None => {
                        let shown = view.to_shown(cursor);
                        let previous = previous_grapheme(&view.text, shown);
                        (previous < shown)
                            .then(|| view.source_of_letters(previous..shown))
                            .flatten()
                    }
                };
                if let Some(range) = range {
                    self.selected_range = range;
                    self.selection_reversed = false;
                }
                if self.selected_range.is_empty() {
                    return;
                }
            } else {
                let previous = previous_grapheme(&self.content, cursor);
                if cursor == previous {
                    return;
                }
                self.select_to(previous, window, cx)
            }
        }
        self.replace_text_in_range(None, "", window, cx)
    }

    pub(super) fn delete(&mut self, _: &Delete, window: &mut Window, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        if self.selected_range.is_empty() {
            let cursor = self.cursor_offset();
            if let Some(view) = self.view(cx) {
                let shown = view.to_shown(cursor);
                let next = next_grapheme(&view.text, shown);
                if let Some(range) = (next > shown)
                    .then(|| view.source_of_letters(shown..next))
                    .flatten()
                {
                    self.selected_range = range;
                    self.selection_reversed = false;
                }
                if self.selected_range.is_empty() {
                    return;
                }
            } else {
                let next = next_grapheme(&self.content, cursor);
                if cursor == next {
                    return;
                }
                self.select_to(next, window, cx)
            }
        }
        self.replace_text_in_range(None, "", window, cx)
    }

    pub(super) fn delete_word_left(
        &mut self,
        _: &DeleteWordLeft,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.disabled {
            return;
        }
        if self.selected_range.is_empty() {
            let offset = self.shown_step(self.cursor_offset(), previous_word, cx);
            self.select_to(offset, window, cx);
        }
        self.replace_text_in_range(None, "", window, cx)
    }

    pub(super) fn enter(&mut self, _: &Enter, window: &mut Window, cx: &mut Context<Self>) {
        if self.multi_line && !self.submit_on_enter {
            self.replace_text_in_range(None, "\n", window, cx);
        } else {
            cx.emit(GTextInputEvent::Submitted);
        }
    }

    pub(super) fn newline(&mut self, _: &Newline, window: &mut Window, cx: &mut Context<Self>) {
        if self.multi_line {
            self.replace_text_in_range(None, "\n", window, cx);
        }
    }

    pub(super) fn paste(&mut self, _: &Paste, window: &mut Window, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            let text = if self.multi_line {
                text.replace("\r\n", "\n")
            } else {
                text.replace(['\r', '\n'], " ")
            };
            self.replace_text_in_range(None, &text, window, cx);
        }
    }

    pub(super) fn copy(&mut self, _: &Copy, _: &mut Window, cx: &mut Context<Self>) {
        if !self.selected_range.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected_range.clone()].to_string(),
            ));
        }
    }

    pub(super) fn cut(&mut self, _: &Cut, window: &mut Window, cx: &mut Context<Self>) {
        if !self.selected_range.is_empty() && !self.disabled {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected_range.clone()].to_string(),
            ));
            self.replace_text_in_range(None, "", window, cx)
        }
    }

    pub(super) fn show_character_palette(
        &mut self,
        _: &ShowCharacterPalette,
        window: &mut Window,
        _: &mut Context<Self>,
    ) {
        window.show_character_palette();
    }

    pub(super) fn edit_in_place(
        &mut self,
        range: Range<usize>,
        text: &str,
        cx: &mut Context<Self>,
    ) {
        if self.disabled
            || range.end > self.content.len()
            || !self.content.is_char_boundary(range.start)
            || !self.content.is_char_boundary(range.end)
        {
            return;
        }
        let shift = |offset: usize| {
            if offset >= range.end {
                offset - range.len() + text.len()
            } else if offset > range.start {
                range.start + text.len()
            } else {
                offset
            }
        };
        self.content.replace_range(range.clone(), text);
        self.selected_range = shift(self.selected_range.start)..shift(self.selected_range.end);
        self.marked_range = None;
        cx.emit(GTextInputEvent::Changed);
        cx.notify();
    }

    pub(super) fn insertion_text(&self, text: &str) -> String {
        if self.multi_line {
            text.to_string()
        } else {
            text.replace(['\r', '\n'], " ")
        }
    }
}
