use gpui::{Bounds, Pixels, Point, WrappedLine, point, px};
use std::ops::Range;
use std::rc::Rc;

pub(super) struct TextLayout {
    pub(super) lines: Rc<Vec<(usize, WrappedLine)>>,
    pub(super) heights: Rc<Vec<Pixels>>,
    pub(super) line_height: Pixels,
    pub(super) origin: Point<Pixels>,
    pub(super) width: Pixels,
    pub(super) text: String,
}

impl TextLayout {
    pub(super) fn empty(bounds: Bounds<Pixels>, line_height: Pixels) -> Self {
        TextLayout {
            lines: Rc::new(vec![(0, WrappedLine::default())]),
            heights: Rc::new(vec![line_height]),
            line_height,
            origin: bounds.origin,
            width: bounds.size.width,
            text: String::new(),
        }
    }

    pub(super) fn line_index(&self, offset: usize) -> usize {
        self.lines
            .iter()
            .rposition(|(start, _)| *start <= offset)
            .unwrap_or(0)
    }

    pub(super) fn row_height(&self, index: usize) -> Pixels {
        self.heights.get(index).copied().unwrap_or(self.line_height)
    }

    pub(super) fn line_top(&self, index: usize) -> Pixels {
        self.lines[..index]
            .iter()
            .enumerate()
            .map(|(i, (_, line))| line.size(self.row_height(i)).height)
            .sum()
    }

    pub(super) fn row_at(&self, y: Pixels) -> (usize, Pixels) {
        let mut top = px(0.);
        for (index, (_, line)) in self.lines.iter().enumerate() {
            let height = self.row_height(index);
            top += line.size(height).height;
            if y < top {
                return (index, height);
            }
        }
        let last = self.lines.len().saturating_sub(1);
        (last, self.row_height(last))
    }

    pub(super) fn rects(&self, range: Range<usize>, full: Pixels) -> Vec<Bounds<Pixels>> {
        let mut rects = Vec::new();
        if range.is_empty() || self.lines.is_empty() {
            return rects;
        }
        let start = self.position(range.start);
        let end = self.position(range.end);
        let mut row = start.y;
        while row <= end.y {
            let (index, height) = self.row_at(row + px(0.5));
            let from = if row == start.y { start.x } else { px(0.) };
            let to = if row == end.y {
                end.x
            } else {
                let line = &self.lines[index].1;
                if line.wrap_boundaries().is_empty() {
                    line.width() + px(4.)
                } else {
                    full
                }
            };
            if to > from {
                rects.push(Bounds::from_corners(
                    point(from, row),
                    point(to, row + height),
                ));
            }
            row += height;
        }
        rects
    }

    pub(super) fn height(&self) -> Pixels {
        self.line_top(self.lines.len())
    }

    pub(super) fn position(&self, offset: usize) -> Point<Pixels> {
        let index = self.line_index(offset);
        let (start, line) = &self.lines[index];
        let local = line
            .position_for_index(offset - start, self.row_height(index))
            .unwrap_or_default();
        point(local.x, local.y + self.line_top(index))
    }

    pub(super) fn offset(&self, position: Point<Pixels>) -> usize {
        let mut top = px(0.);
        for (index, (start, line)) in self.lines.iter().enumerate() {
            let row = self.row_height(index);
            let height = line.size(row).height;
            if position.y < top + height || index == self.lines.len() - 1 {
                let local = point(
                    position.x.max(px(0.)),
                    (position.y - top).clamp(px(0.), height - px(0.5)),
                );
                let found = match line.closest_index_for_position(local, row) {
                    Ok(found) | Err(found) => found,
                };
                return start + found.min(line.len());
            }
            top += height;
        }
        self.text.len()
    }
}
