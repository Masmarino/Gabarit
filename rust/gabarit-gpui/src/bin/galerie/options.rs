use std::path::PathBuf;

use gabarit_gpui::GAppearance;
use gabarit_gpui::tokens::{GGroundSpec, grounds};

pub struct Options {
    pub page: Option<String>,
    pub appearance: Option<GAppearance>,
    pub ground: Option<GGroundSpec>,
    pub height: f32,
    pub journal: Option<PathBuf>,
    pub measure_list: bool,
    pub measure_start: bool,
}

impl Options {
    pub fn read(args: &[String]) -> Self {
        let flag = |name: &str| args.iter().any(|arg| arg == name);
        let value = |name: &str| {
            let at = args.iter().position(|arg| arg == name)?;
            args.get(at + 1).cloned()
        };
        let appearance = match (flag("--dark"), flag("--light")) {
            (true, _) => Some(GAppearance::Dark),
            (_, true) => Some(GAppearance::Light),
            _ => None,
        };
        let ground = value("--ground").map(|name| {
            *grounds::ALL
                .iter()
                .find(|ground| ground.name.eq_ignore_ascii_case(&name))
                .unwrap_or_else(|| panic!("no ground named {name}"))
        });
        Options {
            page: value("--page"),
            appearance,
            ground,
            height: value("--height")
                .and_then(|height| height.parse().ok())
                .unwrap_or(780.),
            journal: value("--journal").map(PathBuf::from),
            measure_list: flag("--measure-list"),
            measure_start: flag("--measure-start"),
        }
    }
}
