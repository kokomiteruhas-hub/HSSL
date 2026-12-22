//! Fondasi bersama: JSON, PRNG deterministik, error, makro serialisasi dan C ABI.
//! Tanpa dependensi eksternal dan tanpa fungsi transendental (hasil identik lintas platform).
pub mod json;
pub mod rng;
pub mod ffi;
pub mod gdext;
pub mod gdext_mock;

pub use json::{Json, Value};
pub use rng::Rng;

/// Versi skema data yang ditulis oleh build ini.
pub const SCHEMA_VERSION: i64 = 5;
/// Versi kontrak API (lihat documentation/API.md).
pub const API_VERSION: &str = "1.0";

pub type NpcId = u32;
pub type Result<T> = std::result::Result<T, String>;

pub fn clamp01(x: f64) -> f64 { if x.is_nan() { 0.0 } else { x.clamp(0.0, 1.0) } }
pub fn clamp11(x: f64) -> f64 { if x.is_nan() { 0.0 } else { x.clamp(-1.0, 1.0) } }
