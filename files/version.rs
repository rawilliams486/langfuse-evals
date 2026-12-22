//! Static build info for Langfuse Evals.

pub const BUILD_VERSION: &str  = "v2.3.19";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "b5b78b8a2136";
pub const BUILD_TIMESTAMP: u64 = 1760140367;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Langfuse Evals", BUILD_VERSION, BUILD_CHANNEL)
}
