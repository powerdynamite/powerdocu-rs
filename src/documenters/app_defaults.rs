//! Port of DefaultChangeHelper.cs and ColourHelper.cs (canvas app control
//! defaults and CSS colour parsing).

use std::collections::HashMap;
use std::sync::OnceLock;

use serde_json::Value;

type Defaults = Vec<(String, HashMap<String, String>)>;

fn defaults() -> &'static Defaults {
    static D: OnceLock<Defaults> = OnceLock::new();
    D.get_or_init(|| {
        let v: Value = serde_json::from_str(include_str!("../../assets/control-defaults.json"))
            .unwrap_or(Value::Null);
        let mut out = Vec::new();
        if let Value::Array(items) = v {
            for item in items {
                if let (Some(name), Some(Value::Object(rules))) =
                    (item.get(0).and_then(Value::as_str), item.get(1))
                {
                    let map = rules
                        .iter()
                        .map(|(k, v)| (k.clone(), v.as_str().unwrap_or_default().to_string()))
                        .collect();
                    out.push((name.to_string(), map));
                }
            }
        }
        out
    })
}

/// The default InvariantScript of a property for a control template, or ""
/// (DefaultChangeHelper.DefaultValueIfUnknown).
pub fn default_value(template: &str, property: &str) -> &'static str {
    defaults()
        .iter()
        .find(|(n, _)| n == template)
        .and_then(|(_, m)| m.get(property))
        .map(String::as_str)
        .unwrap_or("")
}

/// ColourHelper.ParseColor: "#RRGGBB" for a CSS colour, else None.
pub fn parse_color(css: &str) -> Option<String> {
    let css = css.trim().to_lowercase();
    if let Some(hex) = css.strip_prefix('#') {
        return from_html_hex(hex).map(|(r, g, b)| hex6(r, g, b));
    }
    if css.starts_with("rgb") {
        let left = css.find('(')?;
        let right = css.rfind(')')?;
        if right < left {
            return None;
        }
        let parts: Vec<&str> = css[left + 1..right].split(',').collect();
        if parts.len() >= 3 {
            let int = |s: &str| s.trim().parse::<i64>().ok();
            let (r, g, b) = (int(parts[0])?, int(parts[1])?, int(parts[2])?);
            if !(0..=255).contains(&r) || !(0..=255).contains(&g) || !(0..=255).contains(&b) {
                return None;
            }
            if parts.len() == 3 || parts.len() == 4 {
                if parts.len() == 4 {
                    // Alpha is parsed (and must be valid) but ToHtml drops it.
                    let a = parts[3].trim();
                    let v: f32 = a.replace('%', "").trim().parse().ok()?;
                    let alpha = if a.contains('%') || v > 1.0 {
                        v / 100.0
                    } else {
                        v
                    };
                    if !(0.0..=1.0).contains(&alpha) {
                        return None;
                    }
                }
                return Some(hex6(r as u8, g as u8, b as u8));
            }
        }
        return None;
    }
    if css.is_empty() {
        return None;
    }
    named_colour(&css).map(|(r, g, b)| hex6(r, g, b))
}

fn hex6(r: u8, g: u8, b: u8) -> String {
    // ColorTranslator.ToHtml gives a name for a few known colours only when the
    // colour is a known colour; FromArgb colours are never known, so always hex.
    format!("#{r:02X}{g:02X}{b:02X}")
}

fn from_html_hex(hex: &str) -> Option<(u8, u8, u8)> {
    let h = |s: &str| u8::from_str_radix(s, 16).ok();
    match hex.len() {
        6 => Some((h(&hex[0..2])?, h(&hex[2..4])?, h(&hex[4..6])?)),
        3 => {
            let d = |i: usize| h(&hex[i..i + 1]).map(|v| v * 17);
            Some((d(0)?, d(1)?, d(2)?))
        }
        _ => {
            // ColorTranslator.FromHtml parses other lengths as an ARGB integer.
            let v = u32::from_str_radix(hex, 16).ok()?;
            Some(((v >> 16) as u8, (v >> 8) as u8, v as u8))
        }
    }
}

/// System.Drawing known colour names (CSS named colours).
fn named_colour(name: &str) -> Option<(u8, u8, u8)> {
    const C: &[(&str, u32)] = &[
        ("aliceblue", 0xF0F8FF),
        ("antiquewhite", 0xFAEBD7),
        ("aqua", 0x00FFFF),
        ("aquamarine", 0x7FFFD4),
        ("azure", 0xF0FFFF),
        ("beige", 0xF5F5DC),
        ("bisque", 0xFFE4C4),
        ("black", 0x000000),
        ("blanchedalmond", 0xFFEBCD),
        ("blue", 0x0000FF),
        ("blueviolet", 0x8A2BE2),
        ("brown", 0xA52A2A),
        ("burlywood", 0xDEB887),
        ("cadetblue", 0x5F9EA0),
        ("chartreuse", 0x7FFF00),
        ("chocolate", 0xD2691E),
        ("coral", 0xFF7F50),
        ("cornflowerblue", 0x6495ED),
        ("cornsilk", 0xFFF8DC),
        ("crimson", 0xDC143C),
        ("cyan", 0x00FFFF),
        ("darkblue", 0x00008B),
        ("darkcyan", 0x008B8B),
        ("darkgoldenrod", 0xB8860B),
        ("darkgray", 0xA9A9A9),
        ("darkgreen", 0x006400),
        ("darkkhaki", 0xBDB76B),
        ("darkmagenta", 0x8B008B),
        ("darkolivegreen", 0x556B2F),
        ("darkorange", 0xFF8C00),
        ("darkorchid", 0x9932CC),
        ("darkred", 0x8B0000),
        ("darksalmon", 0xE9967A),
        ("darkseagreen", 0x8FBC8F),
        ("darkslateblue", 0x483D8B),
        ("darkslategray", 0x2F4F4F),
        ("darkturquoise", 0x00CED1),
        ("darkviolet", 0x9400D3),
        ("deeppink", 0xFF1493),
        ("deepskyblue", 0x00BFFF),
        ("dimgray", 0x696969),
        ("dodgerblue", 0x1E90FF),
        ("firebrick", 0xB22222),
        ("floralwhite", 0xFFFAF0),
        ("forestgreen", 0x228B22),
        ("fuchsia", 0xFF00FF),
        ("gainsboro", 0xDCDCDC),
        ("ghostwhite", 0xF8F8FF),
        ("gold", 0xFFD700),
        ("goldenrod", 0xDAA520),
        ("gray", 0x808080),
        ("green", 0x008000),
        ("greenyellow", 0xADFF2F),
        ("honeydew", 0xF0FFF0),
        ("hotpink", 0xFF69B4),
        ("indianred", 0xCD5C5C),
        ("indigo", 0x4B0082),
        ("ivory", 0xFFFFF0),
        ("khaki", 0xF0E68C),
        ("lavender", 0xE6E6FA),
        ("lavenderblush", 0xFFF0F5),
        ("lawngreen", 0x7CFC00),
        ("lemonchiffon", 0xFFFACD),
        ("lightblue", 0xADD8E6),
        ("lightcoral", 0xF08080),
        ("lightcyan", 0xE0FFFF),
        ("lightgoldenrodyellow", 0xFAFAD2),
        ("lightgray", 0xD3D3D3),
        ("lightgreen", 0x90EE90),
        ("lightpink", 0xFFB6C1),
        ("lightsalmon", 0xFFA07A),
        ("lightseagreen", 0x20B2AA),
        ("lightskyblue", 0x87CEFA),
        ("lightslategray", 0x778899),
        ("lightsteelblue", 0xB0C4DE),
        ("lightyellow", 0xFFFFE0),
        ("lime", 0x00FF00),
        ("limegreen", 0x32CD32),
        ("linen", 0xFAF0E6),
        ("magenta", 0xFF00FF),
        ("maroon", 0x800000),
        ("mediumaquamarine", 0x66CDAA),
        ("mediumblue", 0x0000CD),
        ("mediumorchid", 0xBA55D3),
        ("mediumpurple", 0x9370DB),
        ("mediumseagreen", 0x3CB371),
        ("mediumslateblue", 0x7B68EE),
        ("mediumspringgreen", 0x00FA9A),
        ("mediumturquoise", 0x48D1CC),
        ("mediumvioletred", 0xC71585),
        ("midnightblue", 0x191970),
        ("mintcream", 0xF5FFFA),
        ("mistyrose", 0xFFE4E1),
        ("moccasin", 0xFFE4B5),
        ("navajowhite", 0xFFDEAD),
        ("navy", 0x000080),
        ("oldlace", 0xFDF5E6),
        ("olive", 0x808000),
        ("olivedrab", 0x6B8E23),
        ("orange", 0xFFA500),
        ("orangered", 0xFF4500),
        ("orchid", 0xDA70D6),
        ("palegoldenrod", 0xEEE8AA),
        ("palegreen", 0x98FB98),
        ("paleturquoise", 0xAFEEEE),
        ("palevioletred", 0xDB7093),
        ("papayawhip", 0xFFEFD5),
        ("peachpuff", 0xFFDAB9),
        ("peru", 0xCD853F),
        ("pink", 0xFFC0CB),
        ("plum", 0xDDA0DD),
        ("powderblue", 0xB0E0E6),
        ("purple", 0x800080),
        ("rebeccapurple", 0x663399),
        ("red", 0xFF0000),
        ("rosybrown", 0xBC8F8F),
        ("royalblue", 0x4169E1),
        ("saddlebrown", 0x8B4513),
        ("salmon", 0xFA8072),
        ("sandybrown", 0xF4A460),
        ("seagreen", 0x2E8B57),
        ("seashell", 0xFFF5EE),
        ("sienna", 0xA0522D),
        ("silver", 0xC0C0C0),
        ("skyblue", 0x87CEEB),
        ("slateblue", 0x6A5ACD),
        ("slategray", 0x708090),
        ("snow", 0xFFFAFA),
        ("springgreen", 0x00FF7F),
        ("steelblue", 0x4682B4),
        ("tan", 0xD2B48C),
        ("teal", 0x008080),
        ("thistle", 0xD8BFD8),
        ("tomato", 0xFF6347),
        ("transparent", 0xFFFFFF),
        ("turquoise", 0x40E0D0),
        ("violet", 0xEE82EE),
        ("wheat", 0xF5DEB3),
        ("white", 0xFFFFFF),
        ("whitesmoke", 0xF5F5F5),
        ("yellow", 0xFFFF00),
        ("yellowgreen", 0x9ACD32),
    ];
    C.iter()
        .find(|(n, _)| *n == name)
        .map(|(_, v)| ((v >> 16) as u8, (v >> 8) as u8, *v as u8))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours() {
        assert_eq!(
            parse_color("RGBA(0, 18, 107, 1)").as_deref(),
            Some("#00126B")
        );
        assert_eq!(parse_color("#fff").as_deref(), Some("#FFFFFF"));
        assert_eq!(parse_color("Red").as_deref(), Some("#FF0000"));
        assert_eq!(parse_color("Self.Color"), None);
        assert_eq!(parse_color(""), None);
    }

    #[test]
    fn defaults_found() {
        assert_eq!(
            default_value("addMedia", "BorderColor"),
            "RGBA(0, 18, 107, 1)"
        );
        assert_eq!(default_value("nothing", "X"), "");
    }
}
