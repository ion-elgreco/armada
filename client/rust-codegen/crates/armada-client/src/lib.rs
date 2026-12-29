//! Exploration: an Armada client generated with buffa + connect-rust (buf plugins) and
//! olai-codegen (`trestle generate`). See `../../README.md` for what works and what does not.

/// The olai-codegen adapters and builders over the connect-rust clients. They do not compile
/// yet for Armada's API, so they are off by default.
#[cfg(feature = "olai-adapters")]
pub mod codegen;
// The generated code names this crate by its external path.
#[cfg(feature = "olai-adapters")]
extern crate self as armada_client;
pub mod connect;
pub mod models;

#[cfg(feature = "olai-adapters")]
pub use codegen::client::*;
#[cfg(feature = "olai-adapters")]
pub use codegen::error;
#[cfg(feature = "olai-adapters")]
pub use error::{Error, Result};
