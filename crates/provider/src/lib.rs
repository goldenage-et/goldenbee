//! Worker-owned provider implementation.
//!
//! The Minara provider implementation is ported here. The Gateway never
//! depends on this crate and never receives provider credentials.

/// Implementation name recorded in diagnostics.
pub const IMPLEMENTATION: &str = "minara";

/// Current provider crate version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn implementation_is_named() {
        assert_eq!(IMPLEMENTATION, "minara");
        assert!(!VERSION.is_empty());
    }
}
