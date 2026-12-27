use super::GTextInput;
use super::caret::{CaretPlace, follow_line, follow_rows};
use super::layout::TextLayout;
use super::marks::{Drawn, Marks};
use super::shaping::{heights, runs_for, shape, shown_text};
use crate::theme::{ActiveTheme, alpha};
use gpui::{
    App, AvailableSpace, Bounds, CursorStyle, Element, ElementId, ElementInputHandler, Entity,
    GlobalElementId, Hitbox, HitboxBehavior, InspectorElementId, LayoutId, PaintQuad, Pixels,
    Point, Role, SharedString, Style, TextAlign, Window, WrappedLine, fill, point, px, relative,
    size,
};
use std::ops::Range;
use std::rc::Rc;

pub(super) struct GTextElement {
    pub(super) input: Entity<GTextInput>,
}

impl Element for GTextElement {
    type RequestLayoutState = ();
    type PrepaintState = Prepaint;

    fn id(&self) -> Option<ElementId> {
        Some(ElementId::Name("g-text".into()))
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let input = self.input.read(cx);
        let line_height = window.line_height();
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        if !input.multi_line {
            style.size.height = line_height.into();
            return (window.request_layout(style, [], cx), ());
        }
        let (min_rows, max_rows) = (input.min_rows as f32, input.max_rows as f32);
        let shown = shown_text(input);
        let color = window.text_style().color;
        let runs = runs_for(
            &shown.text,
            &shown.styles,
            shown.marked.as_ref(),
            window,
            color,
        );
        let layout_id =
            window.request_measured_layout(style, move |known, available, window, _cx| {
                let width = known.width.unwrap_or(match available.width {
                    AvailableSpace::Definite(width) => width,
                    _ => px(10_000.),
                });
                let lines = shape(&shown.text, &runs, Some(width), &shown.scales, window);
                let heights = heights(line_height, lines.len(), &shown.scales, &shown.spacings);
                let height: Pixels = lines
                    .iter()
                    .zip(heights.iter())
                    .map(|((_, line), height)| line.size(*height).height)
                    .sum();
                size(
                    width,
                    height.clamp(line_height * min_rows, line_height * max_rows),
                )
            });
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let colors = cx.theme().colors;
        let input = self.input.read(cx);
        let line_height = window.line_height();
        let shown = shown_text(input);
        let placeholder = shown.placeholder;
        let color = if placeholder {
            input.placeholder_ink.unwrap_or(colors.text_discret)
        } else {
            window.text_style().color
        };
        let view = input.current();
        let to_shown = |offset: usize| view.map_or(offset, |view| view.to_shown(offset));
        let runs = runs_for(
            &shown.text,
            &shown.styles,
            shown.marked.as_ref(),
            window,
            color,
        );
        let wrap = input.multi_line.then_some(bounds.size.width);
        let lines = Rc::new(shape(&shown.text, &runs, wrap, &shown.scales, window));
        let line_heights = Rc::new(heights(
            line_height,
            lines.len(),
            &shown.scales,
            &shown.spacings,
        ));
        let layout = if placeholder {
            TextLayout::empty(bounds, line_height)
        } else {
            TextLayout {
                lines: lines.clone(),
                heights: line_heights.clone(),
                line_height,
                origin: bounds.origin,
                width: bounds.size.width,
                text: shown.text.clone(),
            }
        };
        let cursor = to_shown(input.cursor_offset());
        let caret = CaretPlace::new(&layout, &shown, cursor);
        let followed = (input.cursor_offset(), input.content.len());
        let (scroll, overflow) = if input.multi_line {
            let follow = input.followed != Some(followed);
            follow_rows(input.scroll, &layout, &caret, bounds.size, follow)
        } else {
            let width = lines.first().map_or(px(0.), |(_, line)| line.width());
            (
                follow_line(input.scroll, width, caret.at.x, bounds.size.width),
                px(0.),
            )
        };
        let origin = bounds.origin + scroll;

        let focused = input.focus_handle.is_focused(window);
        let selection = to_shown(input.selected_range.start)..to_shown(input.selected_range.end);
        let caret = (focused && selection.is_empty() && input.caret_visible && !input.disabled)
            .then(|| caret.quad(origin, colors.text_primary));
        let mut drawn = Marks::default();
        if !placeholder {
            if let Some(view) = view {
                drawn = Marks::of(view, &layout, &shown.scales, origin, bounds, window);
            }
            let ground = alpha(colors.accent, if focused { 0.25 } else { 0.12 });
            drawn.grounds.extend(
                layout
                    .rects(selection.clone(), bounds.size.width)
                    .into_iter()
                    .map(|rect| fill(Bounds::new(origin + rect.origin, rect.size), ground)),
            );
        }
        let Marks {
            grounds,
            marks,
            hot,
        } = drawn;
        let hands = hot
            .iter()
            .map(|(area, _)| window.insert_hitbox(*area, HitboxBehavior::Normal))
            .collect();
        let a11y = A11yText {
            label: input.label.clone(),
            value: if placeholder {
                String::new()
            } else {
                shown.text.clone()
            },
            selection,
            multi_line: input.multi_line,
            disabled: input.disabled,
        };
        let stored = TextLayout { origin, ..layout };
        self.input.update(cx, |input, _| {
            input.scroll = scroll;
            input.followed = Some(followed);
            input.overflow = overflow;
            input.layout = Some(stored);
            input.hot = hot;
        });
        Prepaint {
            lines,
            heights: line_heights,
            origin,
            grounds,
            caret,
            marks,
            hands,
            a11y,
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus_handle = self.input.read(cx).focus_handle.clone();
        window.handle_input(
            &focus_handle,
            ElementInputHandler::new(bounds, self.input.clone()),
            cx,
        );
        for hand in &prepaint.hands {
            window.set_cursor_style(CursorStyle::PointingHand, hand);
        }
        window.with_content_mask(Some(gpui::ContentMask { bounds }), |window| {
            for ground in prepaint.grounds.drain(..) {
                window.paint_quad(ground);
            }
            let mut top = px(0.);
            for (index, (_, line)) in prepaint.lines.iter().enumerate() {
                let height = prepaint.heights.get(index).copied().unwrap_or_default();
                line.paint(
                    prepaint.origin + point(px(0.), top),
                    height,
                    TextAlign::Left,
                    None,
                    window,
                    cx,
                )
                .ok();
                top += line.size(height).height;
            }
            for mark in prepaint.marks.drain(..) {
                mark.paint(window, cx);
            }
            if let Some(caret) = prepaint.caret.take() {
                window.paint_quad(caret);
            }
        });
    }

    fn a11y_role(&self) -> Option<Role> {
        Some(Role::TextInput)
    }

    fn a11y_synthetic_children(
        &mut self,
        prepaint: &mut Self::PrepaintState,
        builder: &mut gpui::A11ySubtreeBuilder,
    ) {
        let text = &prepaint.a11y;
        let mut run = gpui::accesskit::Node::new(Role::TextRun);
        run.set_value(text.value.clone());
        run.set_character_lengths(
            text.value
                .chars()
                .map(|c| c.len_utf8() as u8)
                .collect::<Vec<_>>(),
        );
        let run_id = builder.synthetic_node_id(0);
        builder.push_child(run_id, run);
        let characters = |offset: usize| text.value[..offset.min(text.value.len())].chars().count();
        let parent = builder.parent_node();
        parent.set_role(if text.multi_line {
            Role::MultilineTextInput
        } else {
            Role::TextInput
        });
        if !text.label.is_empty() {
            parent.set_label(text.label.to_string());
        }
        parent.set_value(text.value.clone());
        if text.disabled {
            parent.set_disabled();
        }
        parent.set_text_selection(gpui::accesskit::TextSelection {
            anchor: gpui::accesskit::TextPosition {
                node: run_id,
                character_index: characters(text.selection.start),
            },
            focus: gpui::accesskit::TextPosition {
                node: run_id,
                character_index: characters(text.selection.end),
            },
        });
    }
}

pub(super) struct Prepaint {
    lines: Rc<Vec<(usize, WrappedLine)>>,
    heights: Rc<Vec<Pixels>>,
    origin: Point<Pixels>,
    grounds: Vec<PaintQuad>,
    caret: Option<PaintQuad>,
    marks: Vec<Drawn>,
    hands: Vec<Hitbox>,
    a11y: A11yText,
}

#[derive(Clone, Default)]
struct A11yText {
    label: SharedString,
    value: String,
    selection: Range<usize>,
    multi_line: bool,
    disabled: bool,
}
