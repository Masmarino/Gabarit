use unicode_segmentation::UnicodeSegmentation;

pub(super) fn previous_grapheme(text: &str, offset: usize) -> usize {
    text.grapheme_indices(true)
        .rev()
        .find_map(|(index, _)| (index < offset).then_some(index))
        .unwrap_or(0)
}

pub(super) fn next_grapheme(text: &str, offset: usize) -> usize {
    text.grapheme_indices(true)
        .find_map(|(index, _)| (index > offset).then_some(index))
        .unwrap_or(text.len())
}

pub(super) fn previous_word(text: &str, offset: usize) -> usize {
    text.unicode_word_indices()
        .rev()
        .find_map(|(index, _)| (index < offset).then_some(index))
        .unwrap_or(0)
}

pub(super) fn next_word(text: &str, offset: usize) -> usize {
    text.unicode_word_indices()
        .find_map(|(index, word)| (index + word.len() > offset).then_some(index + word.len()))
        .unwrap_or(text.len())
}
