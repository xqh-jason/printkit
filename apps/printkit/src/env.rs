//! Every environment variable the CLI and the service read.
//!
//! User configuration is parsed by `config.rs`; this module is the one place a
//! `PRINTKIT_*` name is written. The `--json` configuration views explain the
//! eight configuration keys; the four debug-only knobs are read at their use
//! site and never widen a release build's behaviour.
//!
//! A new variable belongs here, in `docs/environment.md` and in the use site
//! that reads it. Gate 20 rejects a `PRINTKIT_*` literal anywhere else under
//! `apps/printkit/src`.

/// Overrides the data directory before the config file is read.
pub const DATA_DIR: &str = "PRINTKIT_DATA_DIR";
/// Log level (`off`, `usage-only`, `errors`, `full`).
pub const LOG: &str = "PRINTKIT_LOG";
/// Loopback service port.
pub const PORT: &str = "PRINTKIT_PORT";
/// Renderer instance count.
pub const RENDER_WORKERS: &str = "PRINTKIT_RENDER_WORKERS";
/// Bounded queue length.
pub const QUEUE_MAX: &str = "PRINTKIT_QUEUE_MAX";
/// Queue wait deadline in milliseconds.
pub const QUEUE_TIMEOUT_MS: &str = "PRINTKIT_QUEUE_TIMEOUT_MS";
/// URL fetch timeout in milliseconds.
pub const FETCH_TIMEOUT_MS: &str = "PRINTKIT_FETCH_TIMEOUT_MS";
/// Per-URL fetch byte ceiling.
pub const FETCH_MAX_BYTES: &str = "PRINTKIT_FETCH_MAX_BYTES";

/// Debug build only: let URL items reach loopback and private hosts.
pub const ALLOW_PRIVATE_FETCH: &str = "PRINTKIT_ALLOW_PRIVATE_FETCH";
/// Debug build only: records retention sweep interval in seconds.
#[cfg(debug_assertions)]
pub const RECORDS_SWEEP_SECS: &str = "PRINTKIT_RECORDS_SWEEP_SECS";
/// Debug build only: plugin lease TTL in seconds.
#[cfg(debug_assertions)]
pub const PLUGIN_LEASE_TTL_SECS: &str = "PRINTKIT_PLUGIN_LEASE_TTL_SECS";
/// Debug build only: idle WebSocket connection timeout in seconds.
#[cfg(debug_assertions)]
pub const WS_IDLE_SECS: &str = "PRINTKIT_WS_IDLE_SECS";

/// Platform home directory used for the default data location.
#[cfg(not(windows))]
pub const HOME: &str = "HOME";
/// Windows per-user data root.
#[cfg(windows)]
pub const LOCALAPPDATA: &str = "LOCALAPPDATA";
/// XDG data root on Linux and other Unix systems.
#[cfg(all(not(target_os = "macos"), not(windows)))]
pub const XDG_DATA_HOME: &str = "XDG_DATA_HOME";

/// Configuration keys read once at startup. Order does not matter.
pub const CONFIG_KEYS: [&str; 8] = [
    DATA_DIR,
    LOG,
    PORT,
    RENDER_WORKERS,
    QUEUE_MAX,
    QUEUE_TIMEOUT_MS,
    FETCH_TIMEOUT_MS,
    FETCH_MAX_BYTES,
];

/// Read a debug-only seconds knob. Invalid or absent values leave the caller's
/// default in place; the caller decides whether zero is meaningful.
#[cfg(debug_assertions)]
pub fn debug_secs(name: &str) -> Option<u64> {
    std::env::var(name).ok()?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn configuration_keys_are_unique_and_prefixed() {
        let mut seen = std::collections::BTreeSet::new();
        for key in CONFIG_KEYS {
            assert!(key.starts_with("PRINTKIT_"), "{key}");
            assert!(seen.insert(key), "{key} appears twice");
        }
    }
}
