//! Error types for the ttfx component.

/// Errors in effect rendering.
#[derive(Debug, thiserror::Error)]
pub enum TtfxError {
    /// Unknown effect name.
    #[error("unknown effect: {0}")]
    UnknownEffect(String),

    /// Invalid arguments.
    #[error("invalid args: {0}")]
    InvalidArgs(String),
}
