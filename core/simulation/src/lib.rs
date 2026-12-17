//! Orkestrator: menghubungkan empat engine dan modul pendukung. Berjalan tanpa GUI.
pub mod world;
mod actions;
mod step;
pub mod integrity;

pub use world::{Activity, Config, Npc, Source, Trace, World};
