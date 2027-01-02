//! Clean-room reference model, schema registry, bridge to `swan-family`, and deterministic
//! generators for differential and broken-input testing of the sheer wire format.

#[allow(dead_code, reason = "shared across test binaries and fuzz targets")]
pub mod bridge;
#[allow(dead_code, reason = "shared across test binaries and fuzz targets")]
pub mod model;
#[allow(dead_code, reason = "shared across test binaries and fuzz targets")]
pub mod schemas;
#[allow(dead_code, reason = "shared across test binaries and fuzz targets")]
pub mod synth;
