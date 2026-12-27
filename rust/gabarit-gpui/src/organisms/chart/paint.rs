use gpui::{
    Bounds, Hsla, PathBuilder, Pixels, Point, Window, linear_color_stop, linear_gradient, point,
    px, size,
};

use super::series::{BAR, binned};
use crate::theme::alpha;

pub(super) enum Shape {
    Bars {
        edges: Vec<(Vec<f32>, Vec<f32>)>,
        colors: Vec<Hsla>,
    },
    Curves {
        runs: Vec<(Vec<Vec<(f32, f32, f32)>>, Hsla)>,
        look: Look,
    },
}

#[derive(Clone, Copy)]
pub(super) struct Look {
    pub(super) stroke: f32,
    pub(super) flat: bool,
}

pub(super) fn paint_bars(
    xs: &[f32],
    edges: &[(Vec<f32>, Vec<f32>)],
    colors: &[Hsla],
    bounds: Bounds<Pixels>,
    place: &impl Fn(f32, f32) -> Point<Pixels>,
    window: &mut Window,
) {
    let width = f32::from(bounds.size.width);
    let count = ((width / BAR).floor() as usize).max(1);
    for ((top, bottom), color) in edges.iter().zip(colors) {
        for (index, (from, to)) in binned(xs, top, bottom, count).into_iter().enumerate() {
            let (Some(from), Some(to)) = (from, to) else {
                continue;
            };
            let (high, low) = (place(0., from.max(to)).y, place(0., from.min(to)).y);
            let height = f32::from(low - high).max(0.75);
            let x = bounds.origin.x + px(index as f32 * width / count as f32);
            window.paint_quad(gpui::fill(
                Bounds::new(point(x, high), size(px(BAR - 1.), px(height))),
                *color,
            ));
        }
    }
}

pub(super) fn paint_run(
    run: &[(f32, f32, f32)],
    color: Hsla,
    look: Look,
    place: &impl Fn(f32, f32) -> Point<Pixels>,
    window: &mut Window,
) {
    let (Some(first), Some(last)) = (run.first(), run.last()) else {
        return;
    };
    let start = place(first.0, first.1);
    if run.len() == 1 {
        let mut dot = PathBuilder::stroke(px(2.));
        dot.move_to(start);
        dot.line_to(start + point(px(1.5), px(0.)));
        if let Ok(dot) = dot.build() {
            window.paint_path(dot, color);
        }
        return;
    }
    let mut area = PathBuilder::fill();
    area.move_to(place(first.0, first.2));
    for (x, top, _) in run {
        area.line_to(place(*x, *top));
    }
    for (x, _, bottom) in run.iter().rev() {
        area.line_to(place(*x, *bottom));
    }
    area.line_to(place(last.0, last.2));
    area.close();
    if let Ok(area) = area.build() {
        if look.flat {
            window.paint_path(area, alpha(color, 0.42));
        } else {
            window.paint_path(
                area,
                linear_gradient(
                    180.,
                    linear_color_stop(alpha(color, 0.26), 0.),
                    linear_color_stop(alpha(color, 0.02), 1.),
                ),
            );
        }
    }
    let mut line = PathBuilder::stroke(px(look.stroke));
    line.move_to(start);
    for (x, top, _) in &run[1..] {
        line.line_to(place(*x, *top));
    }
    if let Ok(line) = line.build() {
        window.paint_path(line, color);
    }
}
