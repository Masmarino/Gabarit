use std::fs;
use std::path::{Path, PathBuf};

const LEVELS: [&str; 5] = ["atoms", "molecules", "organisms", "layouts", "pages"];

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

fn read(folder: &Path) -> String {
    rust_files(folder)
        .iter()
        .map(|path| fs::read_to_string(path).unwrap())
        .collect()
}

#[test]
fn every_component_is_in_the_gallery() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let gallery = read(&src.join("bin/galerie"));
    let components: Vec<String> = LEVELS
        .iter()
        .map(|level| read(&src.join(level)))
        .flat_map(|code| {
            code.lines()
                .filter_map(|line| line.strip_prefix("pub struct "))
                .filter_map(|line| line.split([' ', '{', '(', ';', '<']).next())
                .filter(|name| {
                    code.contains(&format!("impl RenderOnce for {name} "))
                        || code.contains(&format!("impl Render for {name} "))
                })
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(components.len() > 100, "{} components", components.len());
    let missing: Vec<_> = components
        .iter()
        .filter(|name| !gallery.contains(&format!("\"{name}\"")))
        .collect();
    assert!(missing.is_empty(), "not in the gallery: {missing:?}");
}
