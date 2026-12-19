//! Core models for QuietHealth.
//!
//! Pure Rust, no native dependencies: `qh-ui` compiles this crate to wasm, so
//! nothing in here can touch sqlite, the filesystem or the network. Storage
//! lives in `qh-store`; the UI only ever sees these types.

pub mod interactions;
pub mod models;
