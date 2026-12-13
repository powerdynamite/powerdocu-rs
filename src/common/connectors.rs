//! Port of ConnectorHelper.cs: connector display names (from connectors.json)
//! and connector icons.
//!
//! PowerDocu keeps connectors.json and the downloaded icons in
//! `<ApplicationData>/PowerDocu/ConnectorIcons`. powerdocu-rs reads the same
//! folder (on Linux and macOS `~/.config/PowerDocu/ConnectorIcons`). If no
//! connectors.json is there, the copy built into the program is used.

use std::path::PathBuf;
use std::sync::OnceLock;

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct ConnectorIcon {
    #[serde(rename = "Name", default)]
    pub name: String,
    #[serde(rename = "Uniquename", default)]
    pub unique_name: String,
    #[serde(rename = "Url", default)]
    pub url: Option<String>,
}

const BUILT_IN: &str = include_str!("../../assets/connectors.json");

pub fn icon_folder() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from))
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("PowerDocu").join("ConnectorIcons")
}

fn icons() -> &'static [ConnectorIcon] {
    static ICONS: OnceLock<Vec<ConnectorIcon>> = OnceLock::new();
    ICONS.get_or_init(|| {
        let local = std::fs::read_to_string(icon_folder().join("connectors.json")).ok();
        local
            .and_then(|t| serde_json::from_str(t.trim_start_matches('\u{feff}')).ok())
            .unwrap_or_else(|| serde_json::from_str(BUILT_IN).unwrap_or_default())
    })
}

pub fn number_of_connectors() -> usize {
    icons().len()
}

/// getConnectorIcon: exact match of the unique name.
pub fn get(unique_name: &str) -> Option<&'static ConnectorIcon> {
    icons().iter().find(|c| c.unique_name == unique_name)
}

/// Display name of a connector, or the unique name if it is not known.
pub fn display_name(unique_name: &str) -> String {
    get(unique_name)
        .map(|c| c.name.clone())
        .unwrap_or_else(|| unique_name.to_string())
}

/// getConnectorIconFile: path of the downloaded icon, if there is one.
pub fn icon_file(unique_name: &str) -> Option<PathBuf> {
    if unique_name.is_empty() {
        return None;
    }
    let p = icon_folder().join(format!("{unique_name}.png"));
    p.is_file().then_some(p)
}

fn find_ci(name: &str) -> Option<&'static ConnectorIcon> {
    icons()
        .iter()
        .find(|c| c.unique_name.eq_ignore_ascii_case(name))
}

/// ResolveConnectorDisplayName
pub fn resolve_display_name(raw: &str) -> String {
    if raw.is_empty() {
        return raw.to_string();
    }
    if let Some(c) = find_ci(raw) {
        return c.name.clone();
    }
    let stripped = if raw.len() >= 7 && raw[..7].eq_ignore_ascii_case("shared_") {
        Some(&raw[7..])
    } else {
        None
    };
    if let Some(s) = stripped
        && let Some(c) = find_ci(s)
    {
        return c.name.clone();
    }
    if raw.contains('.') {
        for seg in raw.split('.') {
            if seg.len() >= 7 && seg[..7].eq_ignore_ascii_case("shared_") {
                let conn = &seg[7..];
                if let Some(c) = find_ci(conn) {
                    return c.name.clone();
                }
                if let Some(h) = conn.rfind('-').filter(|&h| h > 0)
                    && let Some(c) = find_ci(&conn[..h])
                {
                    return c.name.clone();
                }
                return conn.to_string();
            }
        }
    }
    stripped.unwrap_or(raw).to_string()
}

/// ImageHelper.ConvertImageTo32: a 32x32 copy of a PNG icon.
pub fn convert_to_32(src: &std::path::Path, dest: &std::path::Path) -> bool {
    use resvg::tiny_skia::{FilterQuality, Pixmap, PixmapPaint, Transform};
    let Ok(img) = Pixmap::load_png(src) else {
        return false;
    };
    let Some(mut out) = Pixmap::new(32, 32) else {
        return false;
    };
    let t = Transform::from_scale(32.0 / img.width() as f32, 32.0 / img.height() as f32);
    let paint = PixmapPaint {
        quality: FilterQuality::Bicubic,
        ..Default::default()
    };
    out.draw_pixmap(0, 0, img.as_ref(), &paint, t, None);
    out.save_png(dest).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_names() {
        assert_eq!(
            resolve_display_name("shared_office365"),
            "Office 365 Outlook"
        );
        assert_eq!(
            resolve_display_name("commondataserviceforapps"),
            "Microsoft Dataverse"
        );
        assert_eq!(
            resolve_display_name("x.shared_unknownthing.abc"),
            "unknownthing"
        );
    }
}
