use std::f32::consts::{PI, TAU};

use gpui::{
    AnyElement, App, Bounds, Canvas, Hsla, IntoElement, ParentElement, PathBuilder, Pixels,
    RenderOnce, Role, SharedString, Styled, Window, canvas, div, fill, linear_color_stop,
    linear_gradient, point, prelude::*, px, relative, size,
};

use crate::theme::{ActiveTheme, alpha, mix};

fn share_of(share: f32) -> f32 {
    if share.is_finite() {
        share.clamp(0., 1.)
    } else {
        0.
    }
}

#[derive(IntoElement)]
pub struct GProgressBar {
    id: SharedString,
    share: f32,
    height: f32,
    color: Option<Hsla>,
    track: Option<Hsla>,
    from: Option<Hsla>,
    least: f32,
    label: Option<SharedString>,
}

impl GProgressBar {
    pub fn new(id: impl Into<SharedString>, share: f32) -> Self {
        GProgressBar {
            id: id.into(),
            share: share_of(share),
            height: 6.,
            color: None,
            track: None,
            from: None,
            least: 0.,
            label: None,
        }
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    pub fn track(mut self, track: impl Into<Hsla>) -> Self {
        self.track = Some(track.into());
        self
    }

    pub fn from_color(mut self, from: impl Into<Hsla>) -> Self {
        self.from = Some(from.into());
        self
    }

    pub fn at_least(mut self, width: f32) -> Self {
        self.least = width;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl RenderOnce for GProgressBar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let color = self.color.unwrap_or(colors.accent);
        let percent = format!("{} %", (self.share * 100.).round());
        div()
            .id(self.id)
            .role(Role::ProgressIndicator)
            .aria_label(SharedString::from(match self.label {
                Some(label) => format!("{label}, {percent}"),
                None => percent,
            }))
            .w_full()
            .h(px(self.height))
            .rounded_full()
            .bg(self.track.unwrap_or(colors.track))
            .child(
                div()
                    .h_full()
                    .w(relative(self.share))
                    .min_w(px(self.least))
                    .rounded_full()
                    .map(|bar| match self.from {
                        Some(from) => bar.bg(linear_gradient(
                            90.,
                            linear_color_stop(from, 0.),
                            linear_color_stop(color, 1.),
                        )),
                        None => bar.bg(color),
                    }),
            )
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct GRingStyle {
    pub thickness: f32,
    pub track: Hsla,
    pub round: bool,
}

pub(crate) fn paint_ring(
    bounds: Bounds<Pixels>,
    style: GRingStyle,
    parts: &[(f32, Hsla)],
    window: &mut Window,
) {
    arc(bounds, style.thickness, 0., 1., style.track, window);
    let mut from = 0.;
    for (share, color) in parts {
        let to = (from + if share.is_finite() { share.max(0.) } else { 0. }).min(1.);
        if to > from {
            arc(bounds, style.thickness, from, to, *color, window);
            if style.round {
                end(bounds, style.thickness, from, *color, window);
                end(bounds, style.thickness, to, *color, window);
            }
        }
        from = to;
    }
}

fn on_ring(bounds: Bounds<Pixels>, thickness: f32, share: f32) -> gpui::Point<Pixels> {
    let radius = (f32::from(bounds.size.width.min(bounds.size.height)) - thickness) / 2.;
    let angle = share * TAU - PI / 2.;
    let center = bounds.center();
    point(
        center.x + px(radius * angle.cos()),
        center.y + px(radius * angle.sin()),
    )
}

fn arc(
    bounds: Bounds<Pixels>,
    thickness: f32,
    from: f32,
    to: f32,
    color: Hsla,
    window: &mut Window,
) {
    let steps = (((to - from).abs() * 96.).ceil() as usize).max(2);
    let mut line = PathBuilder::stroke(px(thickness));
    for i in 0..=steps {
        let p = on_ring(
            bounds,
            thickness,
            from + (to - from) * i as f32 / steps as f32,
        );
        if i == 0 {
            line.move_to(p)
        } else {
            line.line_to(p)
        }
    }
    if let Ok(line) = line.build() {
        window.paint_path(line, color);
    }
}

fn end(bounds: Bounds<Pixels>, thickness: f32, at: f32, color: Hsla, window: &mut Window) {
    let p = on_ring(bounds, thickness, at);
    let half = px(thickness / 2.);
    let dot = Bounds::new(
        point(p.x - half, p.y - half),
        size(px(thickness), px(thickness)),
    );
    window.paint_quad(fill(dot, color).corner_radii(half));
}

#[derive(IntoElement)]
pub struct GProgressRing {
    id: SharedString,
    share: f32,
    size: f32,
    thickness: f32,
    color: Option<Hsla>,
    track: Option<Hsla>,
    fading: bool,
    glow: Vec<(f32, f32)>,
    label: Option<SharedString>,
    children: Vec<AnyElement>,
}

impl GProgressRing {
    pub fn new(id: impl Into<SharedString>, share: f32) -> Self {
        GProgressRing {
            id: id.into(),
            share: share_of(share),
            size: 40.,
            thickness: 4.,
            color: None,
            track: None,
            fading: false,
            glow: Vec::new(),
            label: None,
            children: Vec::new(),
        }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn thickness(mut self, thickness: f32) -> Self {
        self.thickness = thickness;
        self
    }

    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    pub fn track(mut self, track: impl Into<Hsla>) -> Self {
        self.track = Some(track.into());
        self
    }

    pub fn fading(mut self) -> Self {
        self.fading = true;
        self
    }

    pub fn glowing(mut self) -> Self {
        self.glow = vec![(10., 0.06), (5., 0.1)];
        self
    }

    pub fn glow(mut self, strokes: Vec<(f32, f32)>) -> Self {
        self.glow = strokes;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    fn draw(&self, color: Hsla, track: Hsla) -> Canvas<()> {
        let (share, thickness, fading) = (self.share, self.thickness, self.fading);
        let glow = self.glow.clone();
        let room = if fading && !glow.is_empty() { 4. } else { 0. };
        canvas(
            |_, _, _| {},
            move |bounds, _, window, _| {
                let bounds = bounds.inset(px(room));
                for (more, opacity) in &glow {
                    let wide = bounds.inset(px(-more / 2.));
                    if share > 0. {
                        let (light, stroke) = (alpha(color, *opacity), thickness + more);
                        arc(wide, stroke, 0., share, light, window);
                        if !fading {
                            end(wide, stroke, 0., light, window);
                            end(wide, stroke, share, light, window);
                        }
                    }
                }
                if !fading {
                    let style = GRingStyle {
                        thickness,
                        track,
                        round: true,
                    };
                    paint_ring(bounds, style, &[(share, color)], window);
                    return;
                }
                arc(bounds, thickness, 0., 1., track, window);
                let tint = |f: f32| mix(track, color, 0.35 + 0.65 * f);
                end(bounds, thickness, 0., tint(0.), window);
                let pieces = ((share * 72.).ceil() as usize).max(1);
                for i in 0..pieces {
                    let from = share * i as f32 / pieces as f32;
                    let to = share * (i + 1) as f32 / pieces as f32;
                    let over = (to + 0.002).min(share);
                    arc(
                        bounds,
                        thickness,
                        from,
                        over,
                        tint((from + to) / 2.),
                        window,
                    );
                }
                end(bounds, thickness, share, tint(share), window);
            },
        )
    }
}

impl ParentElement for GProgressRing {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for GProgressRing {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let ring = self.draw(
            self.color.unwrap_or(colors.accent),
            self.track.unwrap_or(colors.track),
        );
        let percent = format!("{} %", (self.share * 100.).round());
        div()
            .id(self.id)
            .role(Role::ProgressIndicator)
            .aria_label(SharedString::from(match self.label {
                Some(label) => format!("{label}, {percent}"),
                None => percent,
            }))
            .relative()
            .flex_none()
            .size(px(self.size))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .child(ring.absolute().top_0().left_0().size_full())
            .children(self.children)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_share_stays_between_none_and_all() {
        assert_eq!(share_of(-1.), 0.);
        assert_eq!(share_of(2.), 1.);
        assert_eq!(share_of(f32::NAN), 0.);
        assert_eq!(share_of(0.3), 0.3);
    }

    #[test]
    fn a_ring_starts_at_the_top_and_turns_clockwise() {
        let bounds = Bounds::new(point(px(0.), px(0.)), size(px(100.), px(100.)));
        let near = |p: gpui::Point<Pixels>, x: f32, y: f32| {
            (f32::from(p.x) - x).abs() < 0.01 && (f32::from(p.y) - y).abs() < 0.01
        };
        assert!(near(on_ring(bounds, 10., 0.), 50., 5.));
        assert!(near(on_ring(bounds, 10., 0.25), 95., 50.));
        assert!(near(on_ring(bounds, 10., 0.5), 50., 95.));
    }
}
