//! SQLCipher storage. The database is encrypted from the first byte; the key
//! comes from the OS keyring (or a passphrase wrapper later), never from disk.
//!
//! Kept out of `qh-core` on purpose: this crate pulls in C dependencies that
//! can never compile to wasm, and the UI depends on `qh-core`.

mod store;

pub use store::Store;
