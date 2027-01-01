mod alpha;
mod shader;
mod suite;

pub use alpha::AlphaTexture;
pub use shader::{ShaderError, load_glsl};
pub use suite::{Check, GpuSuite, check};

pub(crate) use shader::opaque_pipeline;
