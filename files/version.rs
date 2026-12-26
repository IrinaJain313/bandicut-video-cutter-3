//! Static build info for Bandicut Video Cutter 3.

pub const BUILD_VERSION: &str  = "v1.0.17";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "4c8289f78ad2";
pub const BUILD_TIMESTAMP: u64 = 1790181754;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Bandicut Video Cutter 3", BUILD_VERSION, BUILD_CHANNEL)
}
