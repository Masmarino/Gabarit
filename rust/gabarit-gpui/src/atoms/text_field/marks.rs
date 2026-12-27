use super::layout::TextLayout;
use super::pointer::Hot;
use crate::presentation::{GMarkKind, Presented};
use gpui::{
    App, BorderStyle, Bounds, Corners, Edges, Font, FontWeight, Hsla, PaintQuad, Pixels, Point,
    SharedString, TextAlign, TextRun, Window, fill, point, px, quad, size, transparent_black,
};

const ROW_RADIUS: Pixels = px(6.);

pub(super) enum Drawn {
    Quad(PaintQuad),
    Check {
        circle: Bounds<Pixels>,
        color: Hsla,
        font: Font,
    },
}

#[derive(Default)]
pub(super) struct Marks {
    pub(super) grounds: Vec<PaintQuad>,
    pub(super) marks: Vec<Drawn>,
    pub(super) hot: Vec<(Bounds<Pixels>, Hot)>,
}

impl Marks {
    pub(super) fn of(
        view: &Presented,
        layout: &TextLayout,
        scales: &[f32],
        origin: Point<Pixels>,
        bounds: Bounds<Pixels>,
        window: &Window,
    ) -> Self {
        let font_size = window.text_style().font_size.to_pixels(window.rem_size());
        let mut drawn = Marks::default();
        for (at, kind) in &view.marks {
            let position = layout.position(*at);
            let (index, height) = layout.row_at(position.y + px(0.5));
            match kind {
                GMarkKind::Circle {
                    checked,
                    color,
                    check,
                    toggle,
                } => {
                    let scale = scales.get(index).copied().unwrap_or(1.);
                    let diameter = (font_size * scale * 1.1).round();
                    let circle = Bounds::new(
                        origin + point(position.x + px(1.), position.y + (height - diameter) / 2.),
                        size(diameter, diameter),
                    );
                    drawn.circle(circle, *color, checked.then_some(*check), window);
                    if let Some((range, text)) = toggle {
                        drawn.hot.push((
                            circle.dilate(px(4.)),
                            Hot::Toggle(range.clone(), text.clone()),
                        ));
                    }
                }
                GMarkKind::Bar { color } => drawn.quad(quad(
                    Bounds::new(
                        origin + point(position.x + px(2.), position.y + px(2.)),
                        size(px(3.), height - px(4.)),
                    ),
                    px(1.5),
                    *color,
                    px(0.),
                    *color,
                    BorderStyle::Solid,
                )),
                GMarkKind::Row {
                    edges,
                    color,
                    fill,
                    top,
                    first,
                    last,
                } => {
                    let columns: Vec<Pixels> = edges
                        .iter()
                        .map(|(at, _)| origin.x + layout.position(*at).x)
                        .collect();
                    let border = Edges {
                        top: line_if(*top || *first),
                        right: px(1.),
                        bottom: line_if(*last),
                        left: px(1.),
                    };
                    let [left, inner @ .., right] = columns.as_slice() else {
                        continue;
                    };
                    if right > left {
                        let row = Bounds::new(
                            point(*left, origin.y + position.y),
                            size(*right - *left, height),
                        );
                        let corners = row_corners(*first, *last);
                        drawn.table_row(row, inner, corners, border, *color, *fill);
                    }
                }
                GMarkKind::Rule { color } => drawn.quad(fill(
                    Bounds::new(
                        point(bounds.origin.x, origin.y + position.y + height / 2.),
                        size(bounds.size.width, px(1.)),
                    ),
                    *color,
                )),
            }
        }
        for (range, url) in &view.links {
            for rect in layout.rects(range.clone(), bounds.size.width) {
                drawn.hot.push((
                    Bounds::new(origin + rect.origin, rect.size),
                    Hot::Link(url.clone()),
                ));
            }
        }
        drawn.keep_what_is_seen(bounds);
        drawn
    }

    fn quad(&mut self, quad: PaintQuad) {
        self.marks.push(Drawn::Quad(quad));
    }

    fn circle(
        &mut self,
        circle: Bounds<Pixels>,
        color: Hsla,
        check: Option<Hsla>,
        window: &Window,
    ) {
        let (ground, border) = match check {
            Some(_) => (color, px(0.)),
            None => (transparent_black(), px(1.5)),
        };
        self.quad(quad(
            circle,
            circle.size.width / 2.,
            ground,
            border,
            color,
            BorderStyle::Solid,
        ));
        if let Some(check) = check {
            self.marks.push(Drawn::Check {
                circle,
                color: check,
                font: window.text_style().font(),
            });
        }
    }

    fn table_row(
        &mut self,
        row: Bounds<Pixels>,
        inner: &[Pixels],
        corners: Corners<Pixels>,
        border: Edges<Pixels>,
        color: Hsla,
        ground: Option<Hsla>,
    ) {
        if let Some(ground) = ground {
            self.grounds.push(quad(
                row,
                corners,
                ground,
                px(0.),
                transparent_black(),
                BorderStyle::Solid,
            ));
        }
        self.quad(quad(
            row,
            corners,
            transparent_black(),
            border,
            color,
            BorderStyle::Solid,
        ));
        for x in inner {
            self.quad(fill(
                Bounds::new(point(*x, row.origin.y), size(px(1.), row.size.height)),
                color,
            ));
        }
    }

    fn keep_what_is_seen(&mut self, bounds: Bounds<Pixels>) {
        self.hot.retain_mut(|(area, _)| {
            *area = area.intersect(&bounds);
            area.size.width > px(0.) && area.size.height > px(0.)
        });
    }
}

fn line_if(drawn: bool) -> Pixels {
    if drawn { px(1.) } else { px(0.) }
}

fn row_corners(first: bool, last: bool) -> Corners<Pixels> {
    let round = |on: bool| if on { ROW_RADIUS } else { px(0.) };
    Corners {
        top_left: round(first),
        top_right: round(first),
        bottom_left: round(last),
        bottom_right: round(last),
    }
}

impl Drawn {
    pub(super) fn paint(self, window: &mut Window, cx: &mut App) {
        match self {
            Drawn::Quad(quad) => window.paint_quad(quad),
            Drawn::Check {
                circle,
                color,
                mut font,
            } => {
                font.weight = FontWeight::SEMIBOLD;
                let text = SharedString::from("\u{2713}");
                let run = TextRun {
                    len: text.len(),
                    font,
                    color,
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                };
                let height = circle.size.height;
                let check = window
                    .text_system()
                    .shape_line(text, height * 0.7, &[run], None);
                let x = (circle.size.width - check.width) / 2.;
                check
                    .paint(
                        circle.origin + point(x, px(0.)),
                        height,
                        TextAlign::Left,
                        None,
                        window,
                        cx,
                    )
                    .ok();
            }
        }
    }
}
