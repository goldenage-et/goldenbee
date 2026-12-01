//! Goldenbee process and host helpers.
//!
//! This crate stays free of Axum, ADK and SQLx.

/// Current process id.
pub fn process_id() -> u32 {
    std::process::id()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn process_id_is_nonzero() {
        assert_ne!(process_id(), 0);
    }
}
