//! Rounded corners (5.2). GPUI clips a child to a rectangle only: whatever touches a rounded corner carries the radius
//! **itself**.
//!
//! - a picture: [`rounded_image`];
//! - a ground or a veil: `.rounded(…)`, [`top`], [`bottom`], [`GCorners::corners`];
//! - a row or a column in a card: [`in_row`], [`in_column`];
//! - a bordered frame: [`inside`].

use gpui::{Corners, ImageSource, Img, ObjectFit, Pixels, Styled, StyledImage, img, px};

/// Lays corners on an element (its frame's, or only those it touches).
pub trait GCorners: Styled + Sized {
    fn corners(self, corners: Corners<Pixels>) -> Self {
        self.rounded_tl(corners.top_left)
            .rounded_tr(corners.top_right)
            .rounded_bl(corners.bottom_left)
            .rounded_br(corners.bottom_right)
    }
}

impl<E: Styled> GCorners for E {}

fn each(top_left: f32, top_right: f32, bottom_left: f32, bottom_right: f32) -> Corners<Pixels> {
    Corners {
        top_left: px(top_left),
        top_right: px(top_right),
        bottom_left: px(bottom_left),
        bottom_right: px(bottom_right),
    }
}

/// The two top corners (a banner, a header).
pub fn top(radius: f32) -> Corners<Pixels> {
    each(radius, radius, 0., 0.)
}

/// The two bottom corners (a footer).
pub fn bottom(radius: f32) -> Corners<Pixels> {
    each(0., 0., radius, radius)
}

/// The corners of the cell `index` of a row of `count` cells that fills a frame of `radius`.
pub fn in_row(index: usize, count: usize, radius: f32) -> Corners<Pixels> {
    let left = if index == 0 { radius } else { 0. };
    let right = if index + 1 >= count { radius } else { 0. };
    each(left, right, left, right)
}

/// The corners of the line `index` of a list of `count` lines that fills a card of `radius` (its hover, its selection).
pub fn in_column(index: usize, count: usize, radius: f32) -> Corners<Pixels> {
    let top = if index == 0 { radius } else { 0. };
    let bottom = if index + 1 >= count { radius } else { 0. };
    each(top, top, bottom, bottom)
}

/// The radius of the content of a frame of `radius` with an edge of `edge`.
pub fn inside(radius: f32, edge: f32) -> f32 {
    (radius - edge).max(0.)
}

/// A picture that fills its rounded frame; its size is left to set. GPUI keeps the picture's proportions, it may
/// overflow: lay it absolute, in a `flex` frame, or square.
pub fn rounded_image(source: impl Into<ImageSource>, radius: f32) -> Img {
    img(source).rounded(px(radius)).object_fit(ObjectFit::Cover)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_gives_its_ends_the_corners() {
        assert_eq!(in_row(0, 1, 12.), Corners::all(px(12.)));
        assert_eq!(in_row(0, 3, 12.), each(12., 0., 12., 0.));
        assert_eq!(in_row(1, 3, 12.), Corners::all(px(0.)));
        assert_eq!(in_row(2, 3, 12.), each(0., 12., 0., 12.));
    }

    #[test]
    fn a_column_gives_its_ends_the_corners() {
        assert_eq!(in_column(0, 1, 8.), Corners::all(px(8.)));
        assert_eq!(in_column(0, 3, 8.), top(8.));
        assert_eq!(in_column(2, 3, 8.), bottom(8.));
    }

    #[test]
    fn the_radius_inside_an_edge() {
        assert_eq!(inside(14., 1.), 13.);
        assert_eq!(inside(1., 2.), 0.);
    }
}
