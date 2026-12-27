use gpui::{Hsla, SharedString};
use std::ops::Range;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GPresentation {
    pub segments: Vec<GSegment>,
    pub styles: Vec<GStyleSpan>,
    pub lines: Vec<GLineStyle>,
    pub spacings: Vec<GLineSpacing>,
    pub marks: Vec<GMark>,
    pub links: Vec<GLink>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GSegment {
    pub source: Range<usize>,
    pub shown: SharedString,
    pub lead: bool,
}

impl GSegment {
    pub fn hidden(source: Range<usize>) -> Self {
        GSegment {
            source,
            shown: SharedString::default(),
            lead: false,
        }
    }

    pub fn replaced(source: Range<usize>, shown: impl Into<SharedString>) -> Self {
        GSegment {
            source,
            shown: shown.into(),
            lead: false,
        }
    }

    pub fn lead(mut self) -> Self {
        self.lead = true;
        self
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GStyleSpan {
    pub source: Range<usize>,
    pub bold: bool,
    pub italic: bool,
    pub strikethrough: bool,
    pub underline: bool,
    pub monospace: bool,
    pub color: Option<Hsla>,
    pub background: Option<Hsla>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GLineStyle {
    pub line: usize,
    pub scale: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GLineSpacing {
    pub line: usize,
    pub factor: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GMark {
    pub at: usize,
    pub kind: GMarkKind,
}

#[derive(Clone, Debug, PartialEq)]
pub enum GMarkKind {
    Circle {
        checked: bool,
        color: Hsla,
        check: Hsla,
        toggle: Option<(Range<usize>, SharedString)>,
    },
    Bar {
        color: Hsla,
    },
    Rule {
        color: Hsla,
    },
    Row {
        edges: Vec<(usize, usize)>,
        color: Hsla,
        fill: Option<Hsla>,
        top: bool,
        first: bool,
        last: bool,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct GLink {
    pub source: Range<usize>,
    pub url: SharedString,
}
