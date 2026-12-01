//! Shared Goldenbee wire types and small helpers.
//!
//! This crate stays free of Axum, ADK and SQLx.

use serde::{Deserialize, Serialize};

/// Current product version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Non-secret health payload returned by Goldenbee services.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Health {
    /// Stable health state.
    pub status: String,
    /// Service name, such as `gateway` or `worker`.
    pub service: String,
    /// Service version.
    pub version: String,
}

impl Health {
    /// Build a healthy payload for a service.
    pub fn ok(service: impl Into<String>) -> Self {
        Self {
            status: "ok".to_string(),
            service: service.into(),
            version: VERSION.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn health_reports_ok_and_version() {
        let health = Health::ok("gateway");
        assert_eq!(health.status, "ok");
        assert_eq!(health.service, "gateway");
        assert_eq!(health.version, VERSION);
    }
}
