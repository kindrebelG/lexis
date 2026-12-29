//! lexis: a deterministic semantic-space analyzer for source code.
//!
//! Hexagonal layout, dependencies pointing inward:
//! - `core`         vocabulary, abstraction, contexts, links, audit
//! - `ports`        what the application needs from outside
//! - `application`  use cases: analyze, evaluate, calibrate
//! - `adapters`     implementations of the ports
//!
//! The binary's `cli` module is the composition root.

pub mod adapters;
pub mod application;
pub mod core;
pub mod ports;
