//! SigmaOS tools-ttfx component.
//!
//! Rust implementation of `AaryanSinghChauhan09/ttfx`: terminal text effects as a
//! single static binary — a parity port of `terminaltexteffects`.
//!
//! Upstream renders ASCII-art animations frame-by-frame to the
//! terminal. This port implements the effect framework: a deterministic
//! frame generator per effect (beams, fireworks, rain, burn, etc.), a
//! registry by name, and a CLI that plays an effect over input text.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod cli;
pub mod effect;
pub mod error;
pub mod frame;
pub mod registry;

pub use effect::Effect;
pub use error::TtfxError;
pub use frame::{Frame, TermSize};
pub use registry::{all_effects, find_effect};
