use super::color::GChartColor;
use gpui::SharedString;

#[derive(Clone)]
pub struct GChartSeries {
    pub name: SharedString,
    pub color: GChartColor,
    pub values: Vec<f32>,
}

impl GChartSeries {
    pub fn new(name: impl Into<SharedString>, color: GChartColor, values: Vec<f32>) -> Self {
        GChartSeries {
            name: name.into(),
            color,
            values,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Layout {
    #[default]
    Over,
    Stacked,
    Mirrored,
}

pub(super) fn runs(xs: &[f32], top: &[f32], bottom: &[f32]) -> Vec<Vec<(f32, f32, f32)>> {
    let mut runs = Vec::new();
    let mut run = Vec::new();
    for ((x, top), bottom) in xs.iter().zip(top).zip(bottom) {
        if x.is_finite() && top.is_finite() && bottom.is_finite() {
            run.push((*x, *top, *bottom));
        } else if !run.is_empty() {
            runs.push(std::mem::take(&mut run));
        }
    }
    if !run.is_empty() {
        runs.push(run);
    }
    runs
}

pub(super) const BAR: f32 = 3.;

pub(super) fn binned(
    xs: &[f32],
    top: &[f32],
    bottom: &[f32],
    count: usize,
) -> Vec<(Option<f32>, Option<f32>)> {
    let mut sums = vec![(0f32, 0f32, 0u32); count];
    for ((x, t), b) in xs.iter().zip(top).zip(bottom) {
        if t.is_nan() || b.is_nan() || !(0. ..=1.).contains(x) {
            continue;
        }
        let bin = &mut sums[((x * count as f32) as usize).min(count - 1)];
        *bin = (bin.0 + t, bin.1 + b, bin.2 + 1);
    }
    let mean = |s: f32, n: u32| (n > 0).then(|| s / n as f32);
    let mut bars: Vec<_> = sums
        .into_iter()
        .map(|(t, b, n)| (mean(t, n), mean(b, n)))
        .collect();
    for k in 1..count.saturating_sub(1) {
        if bars[k].0.is_none() && bars[k - 1].0.is_some() && bars[k + 1].0.is_some() {
            bars[k] = bars[k - 1];
        }
    }
    bars
}

pub(super) fn edges(
    series: &[GChartSeries],
    max: f32,
    layout: Layout,
) -> Vec<(Vec<f32>, Vec<f32>)> {
    let max = max.max(f32::EPSILON);
    let share = |v: f32| {
        if v.is_nan() {
            v
        } else {
            (v / max).clamp(0., 1.)
        }
    };
    match layout {
        Layout::Over => series
            .iter()
            .map(|s| {
                (
                    s.values.iter().map(|v| share(*v)).collect(),
                    vec![0.; s.values.len()],
                )
            })
            .collect(),
        Layout::Stacked => {
            let mut under: Vec<f32> = Vec::new();
            series
                .iter()
                .map(|s| {
                    under.resize(s.values.len(), 0.);
                    let bottom = under.clone();
                    let top: Vec<f32> = s
                        .values
                        .iter()
                        .zip(&bottom)
                        .map(|(v, b)| {
                            let sum = share(*v) + b;
                            if sum.is_nan() { sum } else { sum.min(1.) }
                        })
                        .collect();
                    under = top.clone();
                    (top, bottom)
                })
                .collect()
        }
        Layout::Mirrored => series
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let way = if i == 0 { 0.5 } else { -0.5 };
                (
                    s.values.iter().map(|v| 0.5 + share(*v) * way).collect(),
                    vec![0.5; s.values.len()],
                )
            })
            .collect(),
    }
}

pub(super) fn nearest(xs: &[f32], series: &[GChartSeries], x: f32) -> Option<usize> {
    let measured = |i: usize| {
        series
            .iter()
            .any(|s| s.values.get(i).is_some_and(|v| v.is_finite()))
    };
    let found = (0..xs.len())
        .filter(|i| measured(*i))
        .min_by(|a, b| (xs[*a] - x).abs().total_cmp(&(xs[*b] - x).abs()))?;
    ((xs[found] - x).abs() < 0.03).then_some(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOLE: f32 = f32::NAN;

    #[test]
    fn a_hole_breaks_the_line() {
        let xs = [0., 0.25, 0.5, 0.75, 1.];
        let top = [0.1, 0.2, HOLE, 0.4, 0.5];
        let runs = runs(&xs, &top, &[0.; 5]);
        assert_eq!(runs.len(), 2);
        assert_eq!((runs[0].len(), runs[1][0].0), (2, 0.75));
    }

    #[test]
    fn the_series_add_up_or_stand_back_to_back() {
        let s = |v: f32| GChartSeries::new("", GChartColor::Blue, vec![v, HOLE]);
        let stacked = edges(&[s(30.), s(20.)], 100., Layout::Stacked);
        assert_eq!(
            (stacked[0].0[0], stacked[1].1[0], stacked[1].0[0]),
            (0.3, 0.3, 0.5)
        );
        assert!(stacked[1].0[1].is_nan());
        let mirrored = edges(&[s(100.), s(50.)], 100., Layout::Mirrored);
        assert_eq!((mirrored[0].0[0], mirrored[1].0[0]), (1., 0.25));
        assert_eq!(edges(&[s(400.)], 100., Layout::Over)[0].0[0], 1.);
    }

    #[test]
    fn the_readout_says_nothing_over_a_hole() {
        let xs = [0., 0.01, 0.5, 0.99, 1.];
        let s = [GChartSeries::new(
            "",
            GChartColor::Blue,
            vec![1., 2., HOLE, 3., 4.],
        )];
        assert_eq!(nearest(&xs, &s, 0.012), Some(1));
        assert_eq!(nearest(&xs, &s, 0.5), None);
        assert_eq!(nearest(&xs, &s, 1.02), Some(4));
    }

    #[test]
    fn the_bars_are_means_and_leave_the_holes() {
        let xs = [0., 0.1, 0.3, 0.9, 1.];
        let top = [0.2, 0.4, 0.6, HOLE, 0.8];
        let bars = binned(&xs, &top, &[0.; 5], 4);
        assert!((bars[0].0.unwrap() - 0.3).abs() < 1e-6);
        assert_eq!(
            (bars[1].0, bars[2].0, bars[3].0),
            (Some(0.6), Some(0.6), Some(0.8))
        );
        let bars = binned(&[0., 0.05, 0.95], &[0.5; 3], &[0.; 3], 10);
        assert!(
            bars[1..9].iter().all(|b| b.0.is_none()),
            "a real hole stays one"
        );
    }
}
