//! Librarian core: rules, rename templates, readiness checks, safe moves,
//! the action journal and undo. No UI or Tauri dependencies, so everything
//! here is unit/integration testable on any OS.

pub mod db;
pub mod engine;
pub mod error;
pub mod exclusions;
pub mod executor;
pub mod fsops;
pub mod hash;
pub mod model;
pub mod planner;
pub mod readiness;
pub mod rules;
pub mod sanitize;
pub mod source;
pub mod template;
pub mod undo;
pub mod watcher;

pub use engine::Engine;
pub use error::{Error, Result};
