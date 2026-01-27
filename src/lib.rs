//! # Moons Simple Grass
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

mod grass_plugin;

pub use grass_plugin::{Grass, GrassConfig, GrassGround, GrassPlugin};
