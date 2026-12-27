use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gabarit_gpui::GLongList;
use gpui::{Context, IntoElement, ListState, Render, Window, canvas, div, prelude::*, px};

use crate::journal::say;
use crate::organisms::long_list_page;

const MESSAGES: usize = 10_000;
const LASTS: Duration = Duration::from_secs(10);
const POINTS_A_SECOND: f64 = 3000.;

/// Scrolls the long list by itself, then says how the frames went and quits.
pub struct Measure {
    list: ListState,
    started: Instant,
    last: Option<Instant>,
    intervals: Vec<f64>,
    cpu: Rc<RefCell<Vec<f64>>>,
}

impl Measure {
    pub fn new() -> Self {
        Measure {
            list: GLongList::state(MESSAGES, true),
            started: Instant::now(),
            last: None,
            intervals: Vec::new(),
            cpu: Rc::default(),
        }
    }
}

impl Render for Measure {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = Instant::now();
        if let Some(last) = self.last.replace(now) {
            let interval = milliseconds(now - last);
            self.intervals.push(interval);
            self.list
                .scroll_by(px(-(POINTS_A_SECOND * interval / 1000.) as f32));
        }
        if now - self.started > LASTS {
            say(&report(&self.intervals, &self.cpu.borrow()));
            cx.quit();
        } else {
            window.request_animation_frame();
        }
        let cpu = self.cpu.clone();
        // Painted last: from the start of the frame's render to the end of its paint.
        let end_of_paint = canvas(
            |_, _, _| {},
            move |_, _, _, _| cpu.borrow_mut().push(milliseconds(now.elapsed())),
        );
        div()
            .relative()
            .size_full()
            .child(long_list_page(self.list.clone()))
            .child(end_of_paint.absolute().size_0())
    }
}

pub fn milliseconds(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1000.
}

fn percentile(values: &[f64], fraction: f64) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let last = sorted.len().saturating_sub(1) as f64;
    sorted
        .get((last * fraction).round() as usize)
        .copied()
        .unwrap_or(0.)
}

fn report(intervals: &[f64], cpu: &[f64]) -> String {
    let mean = intervals.iter().sum::<f64>() / intervals.len().max(1) as f64;
    let median = percentile(intervals, 0.5);
    let late = intervals
        .iter()
        .filter(|interval| **interval > 1.5 * median)
        .count();
    let spread = |values: &[f64]| {
        let [p50, p95, p99, most] =
            [0.5, 0.95, 0.99, 1.].map(|fraction| percentile(values, fraction));
        format!("p50 {p50:.2}, p95 {p95:.2}, p99 {p99:.2}, max {most:.2}")
    };
    format!(
        "frames: {}\nframe interval, ms: mean {mean:.2} ({:.1} frames/s), {}\nframes late (over 1.5 × the median): {late}\nCPU per frame (render to paint), ms: {}",
        intervals.len(),
        1000. / mean,
        spread(intervals),
        spread(cpu),
    )
}
