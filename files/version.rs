//! Static build info for Mcdsp Fb 6500 V7.

pub const BUILD_VERSION: &str  = "v4.8.10";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "6b26a055a216";
pub const BUILD_TIMESTAMP: u64 = 1779089352;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Mcdsp Fb 6500 V7", BUILD_VERSION, BUILD_CHANNEL)
}
