//! KDE publishes its active color scheme in kdeglobals.
use std::{collections::HashMap, path::PathBuf};

pub(super) fn apply(theme: &mut super::Theme) {
    let Some(config) = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|path| !path.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
    else {
        return;
    };
    if let Ok(contents) = std::fs::read_to_string(config.join("kdeglobals")) {
        apply_kde_colors(theme, &contents);
    }
}

fn apply_kde_colors(theme: &mut super::Theme, source: &str) {
    let mut colors = HashMap::new();
    let mut section = "";
    for line in source.lines().map(str::trim) {
        if let Some(name) = line
            .strip_prefix("[Colors:")
            .and_then(|s| s.strip_suffix(']'))
        {
            section = name;
        } else if line.starts_with('[') {
            section = "";
        } else if !section.is_empty() {
            if let Some((key, value)) = line.split_once('=') {
                colors.insert((section, key.trim()), value);
            }
        }
    }
    let hex = |group, key| {
        let mut channels = colors.get(&(group, key))?.split(',');
        let mut channel = || channels.next()?.trim().parse::<u8>().ok();
        let (r, g, b) = (channel()?, channel()?, channel()?);
        Some(format!("#{r:02x}{g:02x}{b:02x}"))
    };
    for (group, role, targets) in [
        (
            "Window",
            "BackgroundNormal",
            &["window", "navigation-background", "sidebar-background"][..],
        ),
        (
            "Window",
            "ForegroundNormal",
            &[
                "window-text",
                "sidebar-selected-text",
                "navigation-selected-text",
                "toolbar-tab-selected-text",
                "settings-tab-selected-text",
            ],
        ),
        ("View", "BackgroundNormal", &["base"]),
        ("View", "BackgroundAlternate", &["alternate-base"]),
        ("View", "ForegroundNormal", &["text"]),
        ("View", "ForegroundInactive", &["placeholder-text"]),
        ("View", "ForegroundLink", &["link"]),
        (
            "Button",
            "BackgroundNormal",
            &[
                "button",
                "sidebar-selected-background",
                "navigation-selected-background",
            ],
        ),
        ("Button", "ForegroundNormal", &["button-text"]),
        ("Button", "BackgroundAlternate", &["mid", "midlight"]),
        ("Selection", "BackgroundNormal", &["highlight", "accent"]),
        ("Selection", "ForegroundNormal", &["highlighted-text"]),
        ("Tooltip", "BackgroundNormal", &["tooltip-base"]),
        ("Tooltip", "ForegroundNormal", &["tooltip-text"]),
    ] {
        if let Some(value) = hex(group, role) {
            for &target in targets {
                // Override fallback entries regardless of which section originally defined them.
                theme.value["colors"][target] = serde_json::Value::String(value.clone());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn kde_palette_takes_precedence_over_the_fallback() {
        let mut theme = crate::Theme::builtin("luna").unwrap();
        super::apply_kde_colors(&mut theme, "[Colors:Window]\nBackgroundNormal=235,236,237\nForegroundNormal=30,40,50\n[Colors:Selection]\nBackgroundNormal=12,34,56\n");
        assert_eq!(
            theme.color("window", egui::Color32::BLACK),
            egui::Color32::from_rgb(235, 236, 237)
        );
        assert_eq!(
            theme.color("navigation-background", egui::Color32::BLACK),
            egui::Color32::from_rgb(235, 236, 237)
        );
        assert_eq!(
            theme.color("highlight", egui::Color32::BLACK),
            egui::Color32::from_rgb(12, 34, 56)
        );
    }
}
