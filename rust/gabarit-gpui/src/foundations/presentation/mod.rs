mod model;
mod presented;
#[cfg(test)]
mod tests;

pub use model::{
    GLineSpacing, GLineStyle, GLink, GMark, GMarkKind, GPresentation, GSegment, GStyleSpan,
};
pub(crate) use presented::Presented;
