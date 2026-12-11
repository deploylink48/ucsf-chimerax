//! Static build info for Ucsf Chimerax.

pub const BUILD_VERSION: &str  = "v1.2.28";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "80b694764bfa";
pub const BUILD_TIMESTAMP: u64 = 1743196091;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Ucsf Chimerax", BUILD_VERSION, BUILD_CHANNEL)
}
