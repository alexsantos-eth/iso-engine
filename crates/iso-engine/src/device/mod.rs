mod about;
#[cfg(target_arch = "wasm32")]
mod page;
mod storage;

pub use about::*;
pub use storage::*;
