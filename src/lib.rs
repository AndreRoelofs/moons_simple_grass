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
//! - Use multiple smaller patches instead of one large patch
//! - Adjust `max_render_distance` and `lod_start_distance` based on your scene
//! - Lower `density` for distant patches
//! - The shader automatically culls blades based on distance and per-blade random values

mod grass_plugin;

pub use grass_plugin::{
    Grass, GrassConfig, GrassGround, GrassMaterial, GrassPlugin, ATTRIBUTE_BLADE_DATA,
};
