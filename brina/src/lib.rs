//! brina is a serialization framework for GraphQL, with its own binary format `sheer`, and turns Rust
//! values into bytes and back: whole, or only the fields that a selection asks for.
//!
//! This crate is the one to depend on. The traits and the codecs stand in [`proto`], which is the crate
//! `brina-proto`, and each feature here is the one of the same name there.
//!
//! The `sheer` format is a draft: its bytes can change with every version, so do not store them yet, and use
//! one version at both ends.
#![no_std]
#![deny(missing_docs, unsafe_code)]

#[doc(inline)]
pub use brina_proto as proto;
