//! Port of PowerDocuReleaseHelper.cs (without the online update check).

/// The PowerDocu version this port follows.
pub const POWERDOCU_VERSION: &str = "3.0.1";

/// Like `DateTime.Now.ToLongDateString() + " " + ToShortTimeString()` (en-US)
/// plus the version.
pub fn timestamp_with_version() -> String {
    let now = chrono::Local::now();
    format!(
        "{} {} with PowerDocu version {} (powerdocu-rs {})",
        now.format("%A, %B %-d, %Y"),
        now.format("%-I:%M %p"),
        POWERDOCU_VERSION,
        env!("CARGO_PKG_VERSION")
    )
}
