use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

const LEVELS: [&str; 6] = [
    "foundations",
    "atoms",
    "molecules",
    "organisms",
    "layouts",
    "pages",
];

const EXEMPT: &[(&str, &str)] = &[
    // The purpose of an action watches what is typed in the field that holds the focus.
    ("hover", "text_field"),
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

#[test]
fn no_level_uses_the_one_above() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut level_of = HashMap::new();
    let mut files = Vec::new();
    for (rank, level) in LEVELS.iter().enumerate() {
        let folder = src.join(level);
        for path in rust_files(&folder) {
            let inside = path.strip_prefix(&folder).unwrap().with_extension("");
            let module = inside.iter().next().unwrap().to_string_lossy().into_owned();
            if module != "mod" {
                level_of.insert(module.clone(), rank);
                files.push((module, rank, fs::read_to_string(&path).unwrap()));
            }
        }
    }
    assert!(files.len() > 100, "the sources moved: {}", files.len());
    let mut upwards = Vec::new();
    for (name, rank, text) in &files {
        for line in text.lines().filter(|l| !l.trim_start().starts_with("//")) {
            for part in line.split("crate::").skip(1) {
                let words: Vec<&str> = part
                    .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                    .collect();
                let used = words.iter().find(|w| !w.is_empty() && !LEVELS.contains(w));
                let Some((used, other)) = used.and_then(|w| Some((*w, *level_of.get(*w)?))) else {
                    continue;
                };
                if other > *rank && !EXEMPT.contains(&(name.as_str(), used)) {
                    upwards.push(format!(
                        "{}/{name} uses {}/{used}",
                        LEVELS[*rank], LEVELS[other]
                    ));
                }
            }
        }
    }
    upwards.sort();
    upwards.dedup();
    assert!(upwards.is_empty(), "upwards:\n{}", upwards.join("\n"));
}
