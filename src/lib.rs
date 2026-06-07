mod animation;
mod asset;
mod draw;
mod instance;
mod loader;
mod material;
mod mesh;
mod renderer;
mod shader;
mod sprite;

pub use animation::AnimationState;
pub use asset::GlbAsset;
pub use draw::{draw_model, draw_sprite};
pub use instance::GlbInstance;
pub use renderer::GlbRenderer;
pub use sprite::GlbSprite;

pub type GlbError = Box<dyn std::error::Error>;
pub type GlbResult<T> = Result<T, GlbError>;
