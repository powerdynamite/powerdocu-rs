//! Files that PowerDocu ships next to its executable.

pub fn access_level_icon(file: &str) -> &'static [u8] {
    match file {
        "global.png" => include_bytes!("../assets/security-role-access-level-global.png"),
        "deep.png" => include_bytes!("../assets/security-role-access-level-deep.png"),
        "local.png" => include_bytes!("../assets/security-role-access-level-local.png"),
        "basic.png" => include_bytes!("../assets/security-role-access-level-basic.png"),
        _ => include_bytes!("../assets/security-role-access-level-none.png"),
    }
}
