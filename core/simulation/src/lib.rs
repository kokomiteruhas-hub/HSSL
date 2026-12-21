//! Orkestrator: menghubungkan empat engine dan modul pendukung. Berjalan tanpa GUI.
pub mod bonds;
pub mod world;
mod actions;
pub mod player;
pub mod demography;
pub mod society;
pub mod dialogue;
pub mod editor;
pub mod reputation;
mod step;
pub mod integrity;

pub use world::{Activity, Approach, Config, Npc, Player, PlayerAction, Source, Trace, World, PLAYER_BASE};
