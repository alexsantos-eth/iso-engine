mod clouds;
mod config;
mod material;
mod shader;

pub use clouds::{CloudConfig, CloudShadows};
pub use config::{SceneConfig, ShadingConfig, WaterLook};
pub use material::{SceneLight, SceneMaterial, SceneWater};
