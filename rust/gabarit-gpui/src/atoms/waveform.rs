use gpui::{
    App, Bounds, Hsla, IntoElement, RenderOnce, Styled, Window, canvas, fill, point, px, size,
};

use crate::theme::{ActiveTheme, alpha};

const BAR: f32 = 3.;
const STEP: f32 = 5.;

pub fn bars_that_fit(width: f32) -> usize {
    (((width + STEP - BAR) / STEP).floor() as usize).max(1)
}

pub fn reduce(levels: &[f32], count: usize) -> Vec<f32> {
    if levels.is_empty() {
        return (0..count)
            .map(|i| {
                let i = i as f32;
                (((i * 1.7).sin().abs() * 14. + (i * 0.6).cos().abs() * 5.) + 2.) / 21.
            })
            .collect();
    }
    (0..count)
        .map(|i| {
            let from = i * levels.len() / count;
            let to = ((i + 1) * levels.len() / count)
                .max(from + 1)
                .min(levels.len());
            levels[from.min(levels.len() - 1)..to]
                .iter()
                .copied()
                .fold(0., f32::max)
        })
        .collect()
}

type Levels = Box<dyn FnOnce(usize) -> Vec<f32>>;

#[derive(IntoElement)]
pub struct GWaveform {
    levels: Levels,
    count: Option<usize>,
    progress: Option<f64>,
    played: Option<Hsla>,
    rest: Option<Hsla>,
    height: f32,
    swing: f32,
}

impl GWaveform {
    pub fn new(levels: Vec<f32>) -> Self {
        let count = levels.len();
        GWaveform {
            count: Some(count),
            ..Self::filling(move |_| levels)
        }
    }

    pub fn filling(levels: impl FnOnce(usize) -> Vec<f32> + 'static) -> Self {
        GWaveform {
            levels: Box::new(levels),
            count: None,
            progress: None,
            played: None,
            rest: None,
            height: 26.,
            swing: 20.,
        }
    }

    pub fn progress(mut self, progress: Option<f64>) -> Self {
        self.progress = progress;
        self
    }

    pub fn colors(mut self, played: impl Into<Hsla>, rest: impl Into<Hsla>) -> Self {
        self.played = Some(played.into());
        self.rest = Some(rest.into());
        self
    }

    pub fn height(mut self, height: f32, swing: f32) -> Self {
        self.height = height;
        self.swing = swing;
        self
    }
}

impl RenderOnce for GWaveform {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let played = self.played.unwrap_or(colors.accent);
        let rest = self.rest.unwrap_or(alpha(colors.text_secondary, 0.6));
        let (levels, count, progress, swing) = (self.levels, self.count, self.progress, self.swing);
        let drawing = canvas(
            |_, _, _| {},
            move |bounds, _, window, _| {
                let fit = count.unwrap_or_else(|| bars_that_fit(f32::from(bounds.size.width)));
                let levels = levels(fit);
                let total = levels.len().max(1) as f64;
                for (at, level) in levels.into_iter().enumerate() {
                    let done = progress.is_some_and(|p| (at as f64 + 0.5) / total <= p);
                    let height = 4. + level.clamp(0., 1.) * swing;
                    let origin = point(
                        bounds.origin.x + px(at as f32 * STEP),
                        bounds.origin.y + (bounds.size.height - px(height)) / 2.,
                    );
                    let bar = Bounds::new(origin, size(px(BAR), px(height)));
                    let color = if done { played } else { rest };
                    window.paint_quad(fill(bar, color).corner_radii(px(BAR / 2.)));
                }
            },
        )
        .h(px(self.height));
        match count {
            Some(count) => drawing
                .flex_none()
                .w(px((count as f32 * STEP - (STEP - BAR)).max(0.))),
            None => drawing.w_full(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sound_keeps_its_peaks() {
        assert_eq!(reduce(&[0.1, 0.9, 0.2, 0.3], 2), vec![0.9, 0.3]);
        assert_eq!(reduce(&[0.5], 3), vec![0.5; 3]);
        assert_eq!(reduce(&[], 28).len(), 28);
        assert!(
            reduce(&[], 28)
                .iter()
                .all(|level| (0. ..=1.).contains(level))
        );
    }

    #[test]
    fn bars_never_go_over() {
        assert_eq!(bars_that_fit(3.), 1);
        assert_eq!(bars_that_fit(8.), 2);
        assert_eq!(bars_that_fit(0.), 1);
    }
}
