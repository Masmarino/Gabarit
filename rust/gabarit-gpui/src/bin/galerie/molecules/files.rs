use crate::kit::*;
use gabarit_gpui::cover::plinth;
use gabarit_gpui::file_tile::{file_card, file_chip};
use gabarit_gpui::mail_paper;
use gabarit_gpui::video_bar::video_track;

const HERE: Level = Level::Molecules;

pub const ENTRIES: &[Entry] = &[
    Entry::new(HERE, "Cover", &["GCover"], cover_page),
    Entry::new(HERE, "Drag preview", &["GDragPreview"], drag_preview_page),
    Entry::new(
        HERE,
        "File tile",
        &["GFileTile", "file_card", "file_chip"],
        file_tile_page,
    ),
    Entry::new(HERE, "GIF tile", &["GGifTile"], gif_tile_page),
    Entry::new(
        HERE,
        "Mail paper",
        &["GPicturePlace", "GBlockEdges", "mail_paper"],
        mail_paper_page,
    ),
    Entry::new(
        HERE,
        "Media row",
        &["GMediaRow", "GLibraryRow", "GTrackRow", "GQueueRow"],
        media_row_page,
    ),
    Entry::new(HERE, "Media tile", &["GMediaTile"], media_tile_page),
    Entry::new(
        HERE,
        "Thumbnail strip",
        &["GThumbnailStrip"],
        thumbnails_page,
    ),
    Entry::new(HERE, "Source tile", &["GSourceTile"], source_tile_page),
    Entry::new(
        HERE,
        "Video bar",
        &["GVideoBar", "video_track"],
        video_bar_page,
    ),
];

fn cover_page(_: &mut Window, cx: &mut App) -> Variants {
    let accent = cx.theme().colors.accent;
    let sized = |cover: GCover| cover.w(px(160.)).h(px(100.));
    one(
        "Color",
        row()
            .child(sized(GCover::new(tokens::radius::GLASS).color(accent)))
            .child(sized(
                GCover::new(tokens::radius::GLASS).color(accent).top_only(),
            )),
    )
    .with("Plinth", plinth(cx).w(px(160.)).h(px(100.)))
}

fn drag_preview_page(_: &mut Window, cx: &mut App) -> Variants {
    one(
        "Under the pointer",
        row()
            .child(GDragPreview::new("Report.pdf").icon("file-pdf"))
            .child(
                GDragPreview::new("Work")
                    .icon("folder")
                    .tint(cx.theme().colors.success),
            ),
    )
}

fn file_tile_page(_: &mut Window, cx: &mut App) -> Variants {
    one("Tile", GFileTile::new("file-pdf", "Report.pdf", "1.2 MB"))
        .with(
            "Card",
            column(320.).child(file_card(
                "card",
                "Open the report",
                "file-text",
                "Report.txt",
                "4 KB",
                cx,
            )),
        )
        .with(
            "Chips",
            row()
                .child(file_chip(
                    "chip",
                    "file-pdf",
                    "Report.pdf",
                    "1.2 MB",
                    false,
                    cx,
                ))
                .child(file_chip(
                    "kept",
                    "file-text",
                    "Notes.txt",
                    "Saved",
                    true,
                    cx,
                )),
        )
}

fn gif_tile_page(_: &mut Window, cx: &mut App) -> Variants {
    one(
        "Loaded, loading, missing",
        row()
            .child(
                GGifTile::new(140., 90., 12.).picture(
                    div()
                        .size_full()
                        .rounded(px(12.))
                        .bg(cx.theme().colors.accent),
                ),
            )
            .child(GGifTile::new(140., 90., 12.))
            .child(GGifTile::new(140., 90., 12.).missing("Not found")),
    )
}

fn mail_paper_page(_: &mut Window, cx: &mut App) -> Variants {
    let colors = cx.theme().colors;
    let edges = GBlockEdges {
        around: Some(colors.border),
        ..Default::default()
    };
    one(
        "A letter",
        mail_paper::paper(None)
            .w(px(460.))
            .child(
                mail_paper::block(None, cx.theme().is_dark(), edges, Some(8.))
                    .child("A block with its edge"),
            )
            .child(mail_paper::quoted(div()).child("What was written before"))
            .child(mail_paper::rule(None))
            .child(mail_paper::button(colors.accent).child("Confirm")),
    )
    .with(
        "A picture that was not loaded",
        GPicturePlace::new(px(220.), px(90.))
            .radius(Some(8.))
            .words(Some("Picture not shown")),
    )
}

fn media_row_page(_: &mut Window, _: &mut App) -> Variants {
    one(
        "Library",
        column(420.).child(GLibraryRow::new("albums", "vinyl-record", "Albums")),
    )
    .with(
        "Media",
        column(420.).child(GMediaRow::new(
            "media",
            "Preludes",
            "12 tracks",
            artwork(44.),
        )),
    )
    .with(
        "Tracks",
        column(420.)
            .child(GTrackRow::numbered("one", "1", "Prelude in C", "Piano").duration("2:14"))
            .child(
                GTrackRow::numbered("two", "2", "Prelude in D", "Piano")
                    .duration("1:48")
                    .playing(true),
            )
            .child(
                GTrackRow::covered("three", artwork(40.), Some("3"), "Prelude in E", "Piano")
                    .duration("3:02"),
            ),
    )
    .with(
        "Queue",
        on_stage()
            .w(px(440.))
            .child(GQueueRow::new(
                "now",
                "Prelude in C",
                "Piano",
                artwork(36.),
                true,
            ))
            .child(GQueueRow::new(
                "next",
                "Prelude in D",
                "Piano",
                artwork(36.),
                false,
            )),
    )
}

fn media_tile_page(_: &mut Window, _: &mut App) -> Variants {
    one(
        "Photo and video, before their picture",
        row()
            .child(GMediaTile::photo(180., 120.))
            .child(GMediaTile::video(180., 120., "0:42")),
    )
}

fn thumbnails_page(window: &mut Window, cx: &mut App) -> Variants {
    let current = state("thumbnails", 1_usize, window, cx);
    let shown = *current.read(cx);
    one(
        "Under a picture shown large",
        on_stage().w(px(420.)).child(
            GThumbnailStrip::new("thumbnails", shown, |rank, of| {
                format!("Picture {rank} of {of}")
            })
            .pictures((0..5).map(|_| GMediaTile::photo(56., 56.)))
            .on_choose(move |index, _, cx| put(&current, index, cx)),
        ),
    )
}

fn source_tile_page(_: &mut Window, _: &mut App) -> Variants {
    one(
        "What can be shared",
        on_stage()
            .flex()
            .gap(px(12.))
            .child(GSourceTile::new("screen", "monitor", "Screen 1"))
            .child(GSourceTile::new("window", "app-window", "Notes")),
    )
}

fn video_bar_page(_: &mut Window, _: &mut App) -> Variants {
    one(
        "Over a video",
        div()
            .w(px(420.))
            .p(px(12.))
            .rounded(px(tokens::radius::GLASS))
            .bg(stage::ground())
            .child(
                GVideoBar::new(
                    GMediaButton::new("play", "play-fill", "Play").on_dark(),
                    "0:21",
                    "1:24",
                )
                .track(video_track(0.25, true)),
            ),
    )
}
