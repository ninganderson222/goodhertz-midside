//! Static build info for Goodhertz Midside.

pub const BUILD_VERSION: &str  = "v4.0.15";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "d3828723d5fe";
pub const BUILD_TIMESTAMP: u64 = 1704044268;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Goodhertz Midside", BUILD_VERSION, BUILD_CHANNEL)
}
