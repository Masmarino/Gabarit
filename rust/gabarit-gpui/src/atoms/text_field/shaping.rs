use super::GTextInput;
use crate::presentation::GStyleSpan;
use crate::tokens::{self};
use gpui::{
    FontStyle, FontWeight, Hsla, Pixels, SharedString, StrikethroughStyle, TextRun, UnderlineStyle,
    Window, WrappedLine, px,
};
use std::ops::Range;

pub(super) struct ShownText {
    pub(super) text: String,
    pub(super) styles: Vec<(Range<usize>, GStyleSpan)>,
    pub(super) scales: Vec<f32>,
    pub(super) spacings: Vec<f32>,
    pub(super) marked: Option<Range<usize>>,
    pub(super) placeholder: bool,
}

pub(super) fn shown_text(input: &GTextInput) -> ShownText {
    if input.content.is_empty() {
        return ShownText {
            text: input.placeholder.to_string(),
            styles: Vec::new(),
            scales: Vec::new(),
            spacings: Vec::new(),
            marked: None,
            placeholder: true,
        };
    }
    match input.current() {
        Some(view) => ShownText {
            text: view.text.clone(),
            styles: view.styles.clone(),
            scales: view.scales.clone(),
            spacings: view.spacings.clone(),
            marked: input
                .marked_range
                .as_ref()
                .map(|marked| view.to_shown(marked.start)..view.to_shown(marked.end)),
            placeholder: false,
        },
        None => ShownText {
            text: input.content.clone(),
            styles: Vec::new(),
            scales: Vec::new(),
            spacings: Vec::new(),
            marked: input.marked_range.clone(),
            placeholder: false,
        },
    }
}

pub(super) fn runs_for(
    text: &str,
    styles: &[(Range<usize>, GStyleSpan)],
    marked: Option<&Range<usize>>,
    window: &Window,
    color: Hsla,
) -> Vec<TextRun> {
    let font = window.text_style().font();
    let run = TextRun {
        len: text.len(),
        font,
        color,
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    if styles.is_empty() && marked.is_none() {
        return vec![run];
    }
    let mut cuts = vec![0, text.len()];
    for (range, _) in styles {
        cuts.push(range.start.min(text.len()));
        cuts.push(range.end.min(text.len()));
    }
    if let Some(marked) = marked {
        cuts.push(marked.start.min(text.len()));
        cuts.push(marked.end.min(text.len()));
    }
    cuts.retain(|cut| text.is_char_boundary(*cut));
    cuts.sort_unstable();
    cuts.dedup();
    let mut runs = Vec::new();
    for window_cuts in cuts.windows(2) {
        let (start, end) = (window_cuts[0], window_cuts[1]);
        let mut piece = TextRun {
            len: end - start,
            ..run.clone()
        };
        for (range, style) in styles {
            if range.start > start || end > range.end {
                continue;
            }
            if style.bold {
                piece.font.weight = FontWeight::SEMIBOLD;
            }
            if style.italic {
                piece.font.style = FontStyle::Italic;
            }
            if style.monospace {
                piece.font.family = tokens::GFamily::Mono.name().into();
            }
            if let Some(color) = style.color {
                piece.color = color;
            }
            if let Some(background) = style.background {
                piece.background_color = Some(background);
            }
        }
        for (range, style) in styles {
            if range.start > start || end > range.end {
                continue;
            }
            if style.underline {
                piece.underline = Some(UnderlineStyle {
                    color: Some(piece.color),
                    thickness: px(1.),
                    wavy: false,
                });
            }
            if style.strikethrough {
                piece.strikethrough = Some(StrikethroughStyle {
                    color: Some(piece.color),
                    thickness: px(1.),
                });
            }
        }
        if marked.is_some_and(|marked| marked.start <= start && end <= marked.end) {
            piece.underline = Some(UnderlineStyle {
                color: Some(piece.color),
                thickness: px(1.0),
                wavy: false,
            });
        }
        runs.push(piece);
    }
    if runs.is_empty() {
        runs.push(run);
    }
    runs
}

pub(super) fn shape(
    text: &str,
    runs: &[TextRun],
    wrap: Option<Pixels>,
    scales: &[f32],
    window: &Window,
) -> Vec<(usize, WrappedLine)> {
    let style = window.text_style();
    let font_size = style.font_size.to_pixels(window.rem_size());
    let mut lines = Vec::new();
    let mut start = 0;
    for (index, line) in text.split('\n').enumerate() {
        let mut line_runs = Vec::new();
        let mut position = 0;
        for run in runs {
            let (run_start, run_end) = (position, position + run.len);
            position = run_end;
            let from = run_start.max(start);
            let to = run_end.min(start + line.len());
            if from < to {
                line_runs.push(TextRun {
                    len: to - from,
                    ..run.clone()
                });
            }
        }
        if line_runs.is_empty() {
            line_runs.push(TextRun {
                len: 0,
                ..runs[0].clone()
            });
        }
        let scale = scales.get(index).copied().unwrap_or(1.);
        let shaped = window
            .text_system()
            .shape_text(
                SharedString::from(line.to_string()),
                font_size * scale,
                &line_runs,
                wrap,
                None,
            )
            .ok()
            .and_then(|mut shaped| shaped.pop())
            .unwrap_or_default();
        lines.push((start, shaped));
        start += line.len() + 1;
    }
    lines
}

pub(super) fn heights(
    line_height: Pixels,
    lines: usize,
    scales: &[f32],
    spacings: &[f32],
) -> Vec<Pixels> {
    (0..lines)
        .map(|index| {
            (line_height
                * scales.get(index).copied().unwrap_or(1.)
                * spacings.get(index).copied().unwrap_or(1.))
            .round()
        })
        .collect()
}
