mod animation;
mod loader;
mod material;
mod mesh;
mod model;
mod shader;

pub use animation::AnimationState;
pub use model::GlbModel;

pub type GlbError = Box<dyn std::error::Error>;
pub type GlbResult<T> = Result<T, GlbError>;
