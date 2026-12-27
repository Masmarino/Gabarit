use super::model::{GMarkKind, GPresentation, GSegment, GStyleSpan};
use gpui::SharedString;
use std::ops::Range;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Piece {
    pub source: Range<usize>,
    pub shown: Range<usize>,
    pub literal: bool,
    pub lead: bool,
}

#[derive(Clone, Debug)]
pub(crate) struct Presented {
    pub source: String,
    pub text: String,
    pub pieces: Vec<Piece>,
    pub styles: Vec<(Range<usize>, GStyleSpan)>,
    pub scales: Vec<f32>,
    pub spacings: Vec<f32>,
    pub marks: Vec<(usize, GMarkKind)>,
    pub links: Vec<(Range<usize>, SharedString)>,
}

impl Presented {
    pub fn new(source: &str, presentation: GPresentation) -> Presented {
        let mut segments: Vec<GSegment> = presentation
            .segments
            .into_iter()
            .filter(|s| {
                s.source.start < s.source.end
                    && s.source.end <= source.len()
                    && source.is_char_boundary(s.source.start)
                    && source.is_char_boundary(s.source.end)
                    && !source[s.source.clone()].contains('\n')
                    && !s.shown.contains('\n')
            })
            .collect();
        segments.sort_by_key(|s| s.source.start);
        let mut pieces = Vec::new();
        let mut text = String::with_capacity(source.len());
        let mut at = 0;
        let literal = |pieces: &mut Vec<Piece>, text: &mut String, range: Range<usize>| {
            if range.is_empty() {
                return;
            }
            let start = text.len();
            text.push_str(&source[range.clone()]);
            pieces.push(Piece {
                source: range,
                shown: start..text.len(),
                literal: true,
                lead: false,
            });
        };
        for segment in segments {
            if segment.source.start < at {
                continue;
            }
            literal(&mut pieces, &mut text, at..segment.source.start);
            let start = text.len();
            text.push_str(&segment.shown);
            pieces.push(Piece {
                source: segment.source.clone(),
                shown: start..text.len(),
                literal: false,
                lead: segment.lead,
            });
            at = segment.source.end;
        }
        literal(&mut pieces, &mut text, at..source.len());
        let mut presented = Presented {
            source: source.to_string(),
            text,
            pieces,
            styles: Vec::new(),
            scales: Vec::new(),
            spacings: Vec::new(),
            marks: Vec::new(),
            links: Vec::new(),
        };
        let lines = source.split('\n').count();
        presented.scales = vec![1.; lines];
        presented.spacings = vec![1.; lines];
        for spacing in presentation.spacings {
            if let Some(factor) = presented.spacings.get_mut(spacing.line)
                && spacing.factor.is_finite()
                && spacing.factor > 0.
            {
                *factor = spacing.factor;
            }
        }
        for line in presentation.lines {
            if let Some(scale) = presented.scales.get_mut(line.line)
                && line.scale.is_finite()
                && line.scale > 0.
            {
                *scale = line.scale;
            }
        }
        let shown = |p: &Presented, range: &Range<usize>| {
            let start = p.shown_start(range.start.min(source.len()));
            let end = p.shown_end(range.end.min(source.len()));
            (start < end).then_some(start..end)
        };
        presented.styles = presentation
            .styles
            .into_iter()
            .filter_map(|s| shown(&presented, &s.source).map(|r| (r, s)))
            .collect();
        presented.links = presentation
            .links
            .into_iter()
            .filter_map(|l| shown(&presented, &l.source).map(|r| (r, l.url)))
            .collect();
        presented.marks = presentation
            .marks
            .into_iter()
            .filter(|m| m.at <= source.len())
            .map(|m| {
                let kind = match m.kind {
                    GMarkKind::Row {
                        edges,
                        color,
                        fill,
                        top,
                        first,
                        last,
                    } => GMarkKind::Row {
                        edges: edges
                            .into_iter()
                            .filter(|(at, _)| *at <= source.len())
                            .map(|(at, letters)| {
                                let start = presented.shown_start(at);
                                let further = presented.text[start..]
                                    .char_indices()
                                    .map(|(i, _)| i)
                                    .chain([presented.text.len() - start])
                                    .nth(letters)
                                    .unwrap_or(presented.text.len() - start);
                                (start + further, 0)
                            })
                            .collect(),
                        color,
                        fill,
                        top,
                        first,
                        last,
                    },
                    kind => kind,
                };
                (presented.shown_start(m.at), kind)
            })
            .collect();
        presented
    }

    fn piece_of_source(&self, offset: usize) -> Option<&Piece> {
        let index = self
            .pieces
            .partition_point(|piece| piece.source.end <= offset);
        self.pieces.get(index).or(self.pieces.last())
    }

    pub fn to_shown(&self, offset: usize) -> usize {
        let Some(piece) = self.piece_of_source(offset) else {
            return 0;
        };
        if offset >= piece.source.end {
            piece.shown.end
        } else if piece.literal {
            piece.shown.start + (offset - piece.source.start)
        } else if offset == piece.source.start && !piece.lead {
            piece.shown.start
        } else {
            piece.shown.end
        }
    }

    fn shown_start(&self, offset: usize) -> usize {
        match self.piece_of_source(offset) {
            Some(piece) if offset < piece.source.end && piece.literal => {
                piece.shown.start + (offset - piece.source.start)
            }
            Some(piece) if offset < piece.source.end => piece.shown.start,
            Some(piece) => piece.shown.end,
            None => 0,
        }
    }

    fn shown_end(&self, offset: usize) -> usize {
        if offset == 0 {
            return 0;
        }
        match self.piece_of_source(offset - 1) {
            Some(piece) if piece.literal => {
                piece.shown.start + (offset.min(piece.source.end) - piece.source.start)
            }
            Some(piece) => piece.shown.end,
            None => 0,
        }
    }

    pub fn to_source(&self, offset: usize) -> usize {
        let offset = offset.min(self.text.len());
        let at_line_end = self.text[offset..].starts_with('\n') || offset == self.text.len();
        let mut best: Option<usize> = None;
        let first = self
            .pieces
            .partition_point(|piece| piece.shown.end < offset);
        for piece in &self.pieces[first..] {
            if piece.shown.start > offset {
                break;
            }
            let places = if piece.literal {
                [
                    Some(piece.source.start + (offset - piece.shown.start)),
                    None,
                ]
            } else {
                let nearer_start = offset > piece.shown.start
                    && offset < piece.shown.end
                    && offset - piece.shown.start < piece.shown.end - offset;
                [
                    ((offset == piece.shown.start || nearer_start) && !piece.lead)
                        .then_some(piece.source.start),
                    (offset == piece.shown.end || (offset > piece.shown.start && !nearer_start))
                        .then_some(piece.source.end),
                ]
            };
            for place in places.into_iter().flatten() {
                best = Some(best.map_or(place, |best| {
                    if at_line_end {
                        best.max(place)
                    } else {
                        best.min(place)
                    }
                }));
            }
        }
        let floor = self.pieces[first..]
            .iter()
            .take_while(|piece| piece.shown.start <= offset)
            .filter(|piece| piece.lead && piece.shown.start == offset)
            .map(|piece| piece.source.end)
            .max();
        match (best, floor) {
            (Some(best), Some(floor)) => best.max(floor),
            (Some(best), None) => best,
            (None, Some(floor)) => floor,
            (None, None) => self.source.len(),
        }
    }

    pub fn piece_showing(&self, offset: usize) -> Option<&Piece> {
        self.pieces
            .iter()
            .find(|piece| piece.shown.start <= offset && offset < piece.shown.end)
    }

    pub fn lead_before(&self, cursor: usize) -> Option<Range<usize>> {
        self.pieces
            .iter()
            .find(|piece| piece.lead && piece.source.end == cursor)
            .map(|piece| piece.source.clone())
    }

    pub fn source_of_letters(&self, shown: Range<usize>) -> Option<Range<usize>> {
        let piece = self.piece_showing(shown.start)?;
        if piece.literal {
            let start = piece.source.start + (shown.start - piece.shown.start);
            let end = piece.source.start + (shown.end.min(piece.shown.end) - piece.shown.start);
            Some(start..end)
        } else {
            Some(piece.source.clone())
        }
    }
}
