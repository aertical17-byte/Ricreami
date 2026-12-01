pub mod animation;
pub mod commands;
pub mod export;
pub mod math;
pub mod mesh;
pub mod render;
pub mod scene;

pub use animation::{ AnimProp, Easing, Keyframe, Track };
pub use commands::{ apply_command, Command, CommandResult };
pub use export::{ export_glb, export_obj };
pub use math::*;
pub use mesh::{ Mesh, PrimitiveKind };
pub use render::{ camera_matrices, project_point, project_scene, render_png, render_to_image, ProjectedObject };
pub use scene::{ Camera, Light, LightKind, Material, Object, Scene, SceneFile };

pub const VERSION: &str = "0.1.0";
