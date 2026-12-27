use super::*;

fn presented(source: &str, segments: Vec<GSegment>) -> Presented {
    Presented::new(
        source,
        GPresentation {
            segments,
            ..Default::default()
        },
    )
}

#[test]
fn hidden_marks_are_not_shown() {
    let p = presented(
        "## Titre **gras**",
        vec![
            GSegment::hidden(0..3).lead(),
            GSegment::hidden(9..11),
            GSegment::hidden(15..17),
        ],
    );
    assert_eq!(p.text, "Titre gras");
    assert_eq!(p.to_source(0), 3);
    assert_eq!(p.to_shown(0), 0);
    assert_eq!(p.to_shown(1), 0);
    assert_eq!(p.to_shown(3), 0);
    assert_eq!(p.to_source(6), 9);
    assert_eq!(p.to_source(10), 17);
    assert_eq!(p.to_source(9), 14);
    assert_eq!(p.to_shown(17), 10);
    assert_eq!(p.to_shown(16), 10);
    assert_eq!(p.to_shown(11), 6);
}

#[test]
fn a_table_row_has_its_edges_in_the_shown_text() {
    let source = "| ab | c |";
    let color = gpui::black();
    let p = Presented::new(
        source,
        GPresentation {
            segments: vec![
                GSegment::replaced(0..2, " "),
                GSegment::replaced(4..7, "   "),
                GSegment::replaced(8..10, " "),
            ],
            marks: vec![GMark {
                at: 0,
                kind: GMarkKind::Row {
                    edges: vec![(0, 0), (4, 1), (8, 1)],
                    color,
                    fill: None,
                    top: true,
                    first: true,
                    last: true,
                },
            }],
            ..Default::default()
        },
    );
    assert_eq!(p.text, " ab   c ");
    assert_eq!(
        p.marks[0].1,
        GMarkKind::Row {
            edges: vec![(0, 0), (4, 0), (8, 0)],
            color,
            fill: None,
            top: true,
            first: true,
            last: true,
        }
    );
    assert_eq!(p.to_source(4), 4);
    assert_eq!(p.to_source(5), 7);
}

#[test]
fn every_shown_place_comes_back() {
    let source = "- [ ] pain **frais**\n# Titre\n> cité";
    let p = presented(
        source,
        vec![
            GSegment::replaced(0..6, "\u{2003} ").lead(),
            GSegment::hidden(11..13),
            GSegment::hidden(18..20),
            GSegment::hidden(21..23).lead(),
            GSegment::replaced(29..31, "\u{2003}").lead(),
        ],
    );
    assert_eq!(p.text, "\u{2003} pain frais\nTitre\n\u{2003}cité");
    let titre = p.text.find("Titre").unwrap();
    assert_eq!(p.to_source(titre), 23);
    for (offset, _) in p.text.char_indices().chain([(p.text.len(), ' ')]) {
        let back = p.to_shown(p.to_source(offset));
        let after = p
            .piece_showing(offset)
            .filter(|piece| !piece.literal)
            .map_or(offset, |piece| piece.shown.end);
        assert_eq!(back, after, "{offset}");
    }
    for offset in 0..=source.len() {
        if source.is_char_boundary(offset) {
            assert!(p.text.is_char_boundary(p.to_shown(offset)), "{offset}");
        }
    }
}

#[test]
fn backspace_after_a_lead_takes_it_away_and_letters_are_their_own_source() {
    let p = presented(
        "- [x] fait",
        vec![GSegment::replaced(0..6, "\u{2003} ").lead()],
    );
    assert_eq!(p.lead_before(6), Some(0..6));
    assert_eq!(p.lead_before(7), None);
    let em = "\u{2003}".len();
    assert_eq!(p.source_of_letters(em + 1..em + 2), Some(6..7));
    assert_eq!(p.source_of_letters(0..em), Some(0..6));
}

#[test]
fn bad_segments_are_left_out() {
    let p = presented(
        "é\nab",
        vec![
            GSegment::hidden(1..2),
            GSegment::hidden(2..4),
            GSegment::hidden(3..9),
            GSegment::hidden(3..4),
            GSegment::hidden(3..5),
        ],
    );
    assert_eq!(p.text, "é\nb");
    assert_eq!(p.scales, vec![1., 1.]);
}

#[test]
fn styles_follow_the_shown_text() {
    let p = Presented::new(
        "a **b** c",
        GPresentation {
            segments: vec![GSegment::hidden(2..4), GSegment::hidden(5..7)],
            styles: vec![GStyleSpan {
                source: 2..7,
                bold: true,
                ..Default::default()
            }],
            links: vec![GLink {
                source: 4..5,
                url: "https://x".into(),
            }],
            ..Default::default()
        },
    );
    assert_eq!(p.text, "a b c");
    assert_eq!(p.styles[0].0, 2..3);
    assert_eq!(p.links[0].0, 2..3);
}
