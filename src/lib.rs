//! # Moons Simple Grass
//! 
//! A simple, performant grass rendering plugin for Bevy.
//! 
//! ## Features
//! 
//! - **GPU-optimized rendering**: Per-blade data encoded in vertex attributes for efficient GPU processing
//! - **Distance-based LOD**: Automatic blade culling and height reduction at distance
//! - **Configurable appearance**: Control density, colors, blade dimensions, and animation
//! - **Wind animation**: Natural-looking sway with configurable speed and intensity
//! 
//! ## Quick Start
//! ```no_run
//! use bevy::prelude::*;
//! use moons_simple_grass::{GrassPlugin, GrassConfig};
//!
//! fn main() {
//!     App::new()
//!         .add_plugins(DefaultPlugins)
//!         .add_plugins(GrassPlugin)
//!         .add_systems(Startup, spawn_grass)
//!         .run();
//! }
//!
//! fn spawn_grass(mut commands: Commands) {
//!     commands.spawn((
//!         GrassConfig {
//!             density: 15,
//!             base_color: Color::srgb(0.2, 0.6, 0.1),
//!             tip_color: Color::srgb(0.5, 0.8, 0.2),
//!             ..Default::default()
//!         },
//!         Transform::from_xyz(0.0, 0.0, 0.0),
//!     ));
//! }
//! ```
//! 
//! ## Performance Tips
//!
//! For large grass fields:
//!
//! - Large patches are automatically split into chunks for efficient frustum culling
//! - Adjust `chunk_size` to control the granularity of frustum culling (default: 8.0)
//! - Adjust `max_render_distance` and `lod_start_distance` based on your scene
//! - The shader automatically culls individual blades based on distance using LOD
//! - Chunks outside the camera frustum are automatically hidden

mod grass_plugin;

pub use grass_plugin::{
    Grass, GrassChunk, GrassConfig, GrassGround, GrassMaterial, GrassPlugin, ATTRIBUTE_BLADE_DATA,
};
