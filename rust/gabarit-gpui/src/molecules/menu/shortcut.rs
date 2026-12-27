use super::keyboard::Modifiers;

pub(super) fn parse_shortcut(keys: &str) -> Option<(Modifiers, String)> {
    let mut modifiers = Modifiers::default();
    let mut parts: Vec<&str> = keys.split('-').collect();
    let key = parts.pop()?;
    for part in parts {
        match part {
            "ctrl" | "control" => modifiers.control = true,
            "alt" | "option" => modifiers.alt = true,
            "shift" => modifiers.shift = true,
            "cmd" | "platform" | "super" | "win" => modifiers.platform = true,
            "secondary" => {
                if cfg!(target_os = "macos") {
                    modifiers.platform = true
                } else {
                    modifiers.control = true
                }
            }
            _ => return None,
        }
    }
    (!key.is_empty()).then(|| (modifiers, key.to_lowercase()))
}

pub fn shortcut_label(keys: &str) -> String {
    shortcut_label_for(keys, cfg!(target_os = "macos"))
}

pub(super) fn shortcut_label_for(keys: &str, mac: bool) -> String {
    let Some((modifiers, key)) = parse_shortcut_for(keys, mac) else {
        return keys.to_owned();
    };
    let key = key_name(&key, mac);
    if mac {
        let mut label = String::new();
        if modifiers.control {
            label.push('⌃');
        }
        if modifiers.alt {
            label.push('⌥');
        }
        if modifiers.shift {
            label.push('⇧');
        }
        if modifiers.platform {
            label.push('⌘');
        }
        label.push_str(&key);
        label
    } else {
        let mut parts: Vec<String> = Vec::new();
        if modifiers.control {
            parts.push("Ctrl".into());
        }
        if modifiers.alt {
            parts.push("Alt".into());
        }
        if modifiers.shift {
            parts.push("Maj".into());
        }
        if modifiers.platform {
            parts.push(if cfg!(windows) { "Win" } else { "Super" }.into());
        }
        parts.push(key);
        parts.join(" + ")
    }
}

fn parse_shortcut_for(keys: &str, mac: bool) -> Option<(Modifiers, String)> {
    let secondary = if mac { "cmd" } else { "ctrl" };
    parse_shortcut(&keys.replace("secondary", secondary))
}

fn key_name(key: &str, mac: bool) -> String {
    let (on_mac, elsewhere) = match key {
        "enter" => ("↩", "Entrée"),
        "escape" => ("⎋", "Échap"),
        "backspace" => ("⌫", "Retour arrière"),
        "delete" => ("⌦", "Suppr"),
        "tab" => ("⇥", "Tab"),
        "space" => ("Espace", "Espace"),
        "up" => ("↑", "↑"),
        "down" => ("↓", "↓"),
        "left" => ("←", "←"),
        "right" => ("→", "→"),
        "home" => ("↖", "Début"),
        "end" => ("↘", "Fin"),
        other => return other.to_uppercase(),
    };
    (if mac { on_mac } else { elsewhere }).to_owned()
}
