//! NeuralBridge core: one implementation shared by the CLI, the MCP server and the GUI.
//!
//! Principles enforced here:
//! - Machine-readable identifiers, error codes and JSON fields are English and stable.
//! - Human-readable text is resolved through the locale catalogs only.
//! - Mutating filesystem work is backup-backed, hash-verified and reversible.
//! - Anti-cheat protected targets and Windows-owned paths are refused.

pub mod compat;
pub mod config;
pub mod deploy;
pub mod doctor;
pub mod engines;
pub mod error;
pub mod games;
pub mod hardware;
pub mod i18n;
pub mod jobs;
pub mod logging;
pub mod perf;
pub mod providers;
pub mod quality;
pub mod resources;
pub mod transactions;
pub mod util;

pub use error::{NbError, Result};
