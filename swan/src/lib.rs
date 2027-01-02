//! swan is a serialization framework for GraphQL, with its own binary format `sheer`, and turns Rust
//! values into bytes and back: whole, or only the fields that a selection asks for.
//!
//! This crate is the one to depend on. The traits and the codecs stand in [`proto`], which is the crate
//! `swan-proto`, and each feature here is the one of the same name there.
//!
//! The `sheer` format is a draft: its bytes can change with every version, so do not store them yet, and use
//! one version at both ends.
#![doc(
  html_logo_url = "https://raw.githubusercontent.com/graphrpc/swan/main/art/logo.webp",
  html_favicon_url = "https://raw.githubusercontent.com/graphrpc/swan/main/art/logo_72x72.png"
)]
#![no_std]
#![deny(missing_docs, unsafe_code)]

#[doc(inline)]
pub use swan_proto as proto;
