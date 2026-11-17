//! Static build info for O And O Browserprivacy 19.

pub const BUILD_VERSION: &str  = "v2.9.8";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "e1a94470b34c";
pub const BUILD_TIMESTAMP: u64 = 1716972317;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "O And O Browserprivacy 19", BUILD_VERSION, BUILD_CHANNEL)
}
