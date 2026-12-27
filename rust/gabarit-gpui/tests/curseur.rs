// GPUI does not let a test read the cursor it asks the system for: this one reads the sources.

use std::fs;
use std::path::{Path, PathBuf};

const REACH: usize = 30;

const EXEMPT: &[(&str, &str)] = &[
    ("organisms/sheet.rs", "close.on_click("),
    ("organisms/sheet.rs", "GIconButton::new("),
    ("atoms/button/close.rs", "cross.on_click("),
    ("molecules/picker.rs", "GMenuItem"),
    ("molecules/thread_line.rs", "GTextLink::new("),
    ("organisms/composer/frame.rs", "GIconButton::new("),
    ("organisms/composer/attachment.rs", "GIconButton::new("),
    // The window's own buttons keep the arrow, as Windows and GNOME draw them.
    (
        "organisms/window_header.rs",
        "window_button_click(area, window)",
    ),
];

fn rust_files(folder: &Path) -> Vec<PathBuf> {
    fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .flat_map(|path| {
            if path.is_dir() {
                rust_files(&path)
            } else {
                vec![path]
            }
        })
        .collect()
}

fn sources() -> Vec<(String, Vec<String>)> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let levels = [
        "foundations",
        "atoms",
        "molecules",
        "organisms",
        "layouts",
        "pages",
    ];
    let mut files: Vec<_> = levels
        .iter()
        .flat_map(|level| rust_files(&src.join(level)))
        .collect();
    assert!(files.len() > 40, "the sources moved: {} files", files.len());
    files.sort();
    files
        .into_iter()
        .map(|path| {
            let name = path
                .strip_prefix(&src)
                .unwrap()
                .to_string_lossy()
                .into_owned();
            let lines = fs::read_to_string(&path)
                .unwrap()
                .lines()
                .map(str::to_owned)
                .collect();
            (name, lines)
        })
        .collect()
}

fn exempt(file: &str, lines: &[String], at: usize) -> bool {
    EXEMPT.iter().any(|(name, mark)| {
        *name == file
            && lines[at.saturating_sub(4)..=at]
                .iter()
                .any(|l| l.contains(mark))
    })
}

#[test]
fn every_click_has_the_hand() {
    let mut missing = Vec::new();
    for (file, lines) in sources() {
        for (at, line) in lines.iter().enumerate() {
            let code = line.trim_start();
            if code.starts_with("//") || !code.contains(".on_click(") || exempt(&file, &lines, at) {
                continue;
            }
            let near = &lines[at.saturating_sub(REACH)..=at];
            if !near.iter().any(|l| {
                ["PointingHand", "cursor_pointer()", "IBeam"]
                    .iter()
                    .any(|hand| l.contains(hand))
            }) {
                missing.push(format!("{file}:{}: {}", at + 1, code));
            }
        }
    }
    assert!(
        missing.is_empty(),
        "clicked without the hand:\n{}",
        missing.join("\n")
    );
}

#[test]
fn the_arrow_only_on_the_window_and_its_buttons() {
    let arrows: Vec<_> = sources()
        .into_iter()
        .flat_map(|(file, lines)| {
            lines
                .iter()
                .enumerate()
                .filter(|(_, l)| l.contains("CursorStyle::Arrow"))
                .map(|(at, _)| format!("{file}:{}", at + 1))
                .collect::<Vec<_>>()
        })
        .collect();
    // The frame around the window's content shows the resizing cursors.
    assert_eq!(arrows.len(), 2, "the arrow asked for at {arrows:?}");
    assert!(
        arrows[0].starts_with("layouts/window/frame.rs:"),
        "{arrows:?}"
    );
    assert!(
        arrows[1].starts_with("organisms/window_header.rs:"),
        "{arrows:?}"
    );
}
