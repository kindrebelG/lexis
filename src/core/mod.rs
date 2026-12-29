//! The core: what lexis knows about vocabulary, abstraction altitude,
//! bounded contexts and separation of concerns. Pure computation over text,
//! enforced by `tests/architecture.rs`.

pub mod abstraction;
pub mod analysis;
pub mod audit;
pub mod contexts;
pub mod corpus;
pub mod declarations;
pub mod diagnosis;
pub mod fingerprint;
pub mod grading;
pub mod leftovers;
pub mod packet;
pub mod reading;
pub mod semantic_map;
pub mod vocabulary;
