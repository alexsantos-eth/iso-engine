#![deny(unsafe_code)]
#![deny(missing_docs)]
#![doc = include_str!("../README.md")]

pub use iso_engine_core::*;
pub use macroquad;

#[doc = include_str!("audio/mod.md")]
pub mod audio;
#[doc = include_str!("blocks/mod.md")]
pub mod blocks;
#[doc = include_str!("device/mod.md")]
pub mod device;
#[doc = include_str!("game/mod.md")]
pub mod game;
#[doc = include_str!("gpu/mod.md")]
pub mod gpu;
#[doc = include_str!("guide/mod.md")]
pub mod guide;
#[doc = include_str!("input/mod.md")]
pub mod input;
#[doc = include_str!("lights/mod.md")]
pub mod lights;
#[doc = include_str!("loading/mod.md")]
pub mod loading;
#[doc = include_str!("maker/mod.md")]
pub mod maker;
#[doc = include_str!("minimap/mod.md")]
pub mod minimap;
#[doc = include_str!("particles/mod.md")]
pub mod particles;
#[doc = include_str!("prelude/mod.md")]
pub mod prelude;
#[doc = include_str!("presentation/mod.md")]
pub mod presentation;
#[doc = include_str!("reflections/mod.md")]
pub mod reflections;
#[doc = include_str!("scene/mod.md")]
pub mod scene;
#[doc = include_str!("shadows/mod.md")]
pub mod shadows;
#[doc = include_str!("sprites/mod.md")]
pub mod sprites;
#[doc = include_str!("testbed/mod.md")]
pub mod testbed;
