use super::layout::TextLayout;
use super::shaping::ShownText;
use gpui::{Bounds, Hsla, PaintQuad, Pixels, Point, Size, fill, point, px, size};

pub(super) struct CaretPlace {
    pub(super) at: Point<Pixels>,
    row: Pixels,
    height: Pixels,
    inset: Pixels,
}

impl CaretPlace {
    pub(super) fn new(layout: &TextLayout, shown: &ShownText, cursor: usize) -> Self {
        let at = if shown.placeholder {
            Point::default()
        } else {
            layout.position(cursor)
        };
        let (line, row) = layout.row_at(at.y + px(0.5));
        let spacing = shown.spacings.get(line).copied().unwrap_or(1.).max(1.);
        let height = (row / spacing).round();
        CaretPlace {
            at,
            row,
            height,
            inset: ((row - height) / 2.).round(),
        }
    }

    pub(super) fn quad(&self, origin: Point<Pixels>, color: Hsla) -> PaintQuad {
        fill(
            Bounds::new(
                origin + self.at + point(px(0.), self.inset + px(1.)),
                size(px(2.), self.height - px(2.)),
            ),
            color,
        )
    }
}

pub(super) fn follow_rows(
    scroll: Point<Pixels>,
    layout: &TextLayout,
    caret: &CaretPlace,
    room: Size<Pixels>,
    follow: bool,
) -> (Point<Pixels>, Pixels) {
    let height = layout.height();
    let mut y = scroll.y;
    if follow && caret.at.y + y < px(0.) {
        y = -caret.at.y;
    } else if follow && caret.at.y + caret.row + y > room.height {
        y = room.height - caret.at.y - caret.row;
    }
    let y = y.min(px(0.)).max((room.height - height).min(px(0.)));
    (point(px(0.), y), (height - room.height).max(px(0.)))
}

pub(super) fn follow_line(
    scroll: Point<Pixels>,
    text: Pixels,
    caret: Pixels,
    room: Pixels,
) -> Point<Pixels> {
    let margin = px(2.);
    let mut x = scroll.x;
    if caret + x < px(0.) {
        x = -caret;
    } else if caret + x > room - margin {
        x = room - margin - caret;
    }
    point(
        x.min(px(0.)).max((room - margin - text).min(px(0.))),
        px(0.),
    )
}
