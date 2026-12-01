//! Goldenbee Worker runtime.
//!
//! The Worker owns Agents, Sessions, workspace, tools, MCP connections, local
//! memory and provider configuration. It connects outbound to one Gateway.

pub use common::VERSION as COMMON_VERSION;
pub use platform::process_id;
pub use provider::IMPLEMENTATION as PROVIDER_IMPLEMENTATION;

/// Current Worker runtime version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
