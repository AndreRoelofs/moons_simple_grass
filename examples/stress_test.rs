//! Grass Rendering Stress Test
//! 
//! This example spawns a large grass field to benchmark rendering performance.
//! Use it to test the chunking system, frustum culling, and LOD optimizations.
//!
//! Controls:
//! - WASD: Move camera
//! - Q/E: Up/Down
//! - F1: Toggle FPS display
//! - Escape: Exit

use bevy::{
    diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    prelude::*,
};
use moons_simple_grass::{GrassConfig, GrassPlugin};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Grass Stress Test - Press F1 for FPS".into(),
                present_mode: bevy::window::PresentMode::AutoNoVsync, // Uncapped for benchmarking
                ..default()
            }),
            ..default()
        }))
        .add_plugins(FrameTimeDiagnosticsPlugin::default())
        .add_plugins(GrassPlugin)
        .insert_resource(StressTestConfig::default())
        .insert_resource(CameraController::default())
        .add_systems(Startup, setup)
        .add_systems(Update, camera_controller)
        .add_systems(Update, display_fps)
        .add_systems(Update, toggle_fps_display)
        .add_systems(Update, close_on_esc)
        .run();
}

#[derive(Resource)]
struct StressTestConfig {
    /// Grid size (total patches = grid_size^2)
    grid_size: i32,
    /// Patch size for each grass patch
    patch_size: f32,
    /// Spacing between patches
    spacing: f32,
    /// Grass density per patch
    density: u32,
    /// Show FPS counter
    show_fps: bool,
}

impl Default for StressTestConfig {
    fn default() -> Self {
        Self {
            grid_size: 10,      // 10x10 = 100 grass patches
            patch_size: 10.0,   // Each patch is 10x10 units
            spacing: 10.0,      // No gap between patches
            density: 20,        // 20x20 = 400 blades per patch
            show_fps: true,
        }
    }
}

#[derive(Resource)]
struct CameraController {
    speed: f32,
    yaw: f32,
    pitch: f32,
}

impl Default for CameraController {
    fn default() -> Self {
        Self {
            speed: 20.0,
            yaw: -45.0_f32.to_radians(),
            pitch: -30.0_f32.to_radians(),
        }
    }
}

#[derive(Component)]
struct FpsText;

fn setup(
    mut commands: Commands,
    config: Res<StressTestConfig>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Calculate total stats
    let total_patches = config.grid_size * config.grid_size;
    let blades_per_patch = config.density * config.density;
    let total_blades = total_patches as u64 * blades_per_patch as u64;
    let total_vertices = total_blades * 5; // 5 vertices per blade
    let total_triangles = total_blades * 3; // 3 triangles per blade

    info!("=== GRASS STRESS TEST ===");
    info!("Grid: {}x{} patches", config.grid_size, config.grid_size);
    info!("Total patches: {}", total_patches);
    info!("Blades per patch: {} ({}x{})", blades_per_patch, config.density, config.density);
    info!("Total grass blades: {}", total_blades);
    info!("Total vertices: {}", total_vertices);
    info!("Total triangles: {}", total_triangles);
    info!("========================");

    // Camera
    let field_center = config.grid_size as f32 * config.spacing / 2.0;
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(field_center, 30.0, field_center + 50.0)
            .looking_at(Vec3::new(field_center, 0.0, field_center), Vec3::Y),
        Projection::Perspective(PerspectiveProjection {
            fov: 60.0_f32.to_radians(),
            ..default()
        }),
        AmbientLight {
            color: Color::srgb(0.6, 0.7, 1.0),
            brightness: 400.0,
            affects_lightmapped_meshes: true,
        },
    ));

    // Directional light (sun)
    commands.spawn((
        DirectionalLight {
            illuminance: 10000.0,
            shadows_enabled: false, // Disable shadows for benchmark
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.5, 0.5, 0.0)),
    ));

    // Ground plane
    let ground_size = config.grid_size as f32 * config.spacing + config.patch_size;
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(ground_size, ground_size))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.2, 0.15, 0.1),
            perceptual_roughness: 0.9,
            ..default()
        })),
        Transform::from_xyz(field_center, -0.01, field_center),
    ));

    // Spawn grass patches in a grid
    let half_grid = config.grid_size / 2;
    for x in -half_grid..half_grid {
        for z in -half_grid..half_grid {
            let pos_x = (x as f32 + 0.5) * config.spacing + field_center;
            let pos_z = (z as f32 + 0.5) * config.spacing + field_center;

            // Vary grass color slightly based on position for visual interest
            let hue_variation = ((x + z) as f32 * 0.02).sin() * 0.1;
            
            commands.spawn((
                GrassConfig {
                    density: config.density,
                    base_color: Color::srgb(0.15 + hue_variation, 0.5, 0.1),
                    tip_color: Color::srgb(0.5 + hue_variation, 0.8, 0.2),
                    sway_speed: 0.5,
                    sway_intensity: 0.4,
                    patch_size: config.patch_size,
                    spawn_ground: false, // We have our own ground
                    lod_culling: true,
                    max_render_distance: 100.0,
                    lod_start_distance: 30.0,
                    chunk_size: 5.0, // Chunk for frustum culling
                    ..default()
                },
                Transform::from_xyz(pos_x, 0.0, pos_z),
            ));
        }
    }

    // FPS counter UI
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(10.0),
            top: Val::Px(10.0),
            padding: UiRect::all(Val::Px(5.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.7)),
    )).with_children(|parent| {
        parent.spawn((
            Text::new("FPS: --"),
            TextFont {
                font_size: 20.0,
                ..default()
            },
            TextColor(Color::WHITE),
            FpsText,
        ));
    });

    // Instructions
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(10.0),
            bottom: Val::Px(10.0),
            padding: UiRect::all(Val::Px(5.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.5)),
    )).with_children(|parent| {
        parent.spawn((
            Text::new(format!(
                "Stress Test: {} patches, {} blades total\n\
                WASD: Move | Q/E: Up/Down | Arrow keys: Rotate\n\
                F1: Toggle FPS | Esc: Exit",
                total_patches, total_blades
            )),
            TextFont {
                font_size: 14.0,
                ..default()
            },
            TextColor(Color::srgb(0.8, 0.8, 0.8)),
        ));
    });
}

fn camera_controller(
    time: Res<Time>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut controller: ResMut<CameraController>,
    mut camera_query: Query<&mut Transform, With<Camera3d>>,
) {
    let Ok(mut transform) = camera_query.single_mut() else {
        return;
    };

    // Arrow keys to rotate
    let rotation_speed = 1.0;
    if keyboard.pressed(KeyCode::ArrowLeft) {
        controller.yaw += rotation_speed * time.delta_secs();
    }
    if keyboard.pressed(KeyCode::ArrowRight) {
        controller.yaw -= rotation_speed * time.delta_secs();
    }
    if keyboard.pressed(KeyCode::ArrowUp) {
        controller.pitch = (controller.pitch + rotation_speed * time.delta_secs())
            .clamp(-89.0_f32.to_radians(), 89.0_f32.to_radians());
    }
    if keyboard.pressed(KeyCode::ArrowDown) {
        controller.pitch = (controller.pitch - rotation_speed * time.delta_secs())
            .clamp(-89.0_f32.to_radians(), 89.0_f32.to_radians());
    }

    transform.rotation = Quat::from_euler(EulerRot::YXZ, controller.yaw, controller.pitch, 0.0);

    // WASD movement
    let mut velocity = Vec3::ZERO;
    let forward = transform.forward();
    let right = transform.right();

    if keyboard.pressed(KeyCode::KeyW) {
        velocity += *forward;
    }
    if keyboard.pressed(KeyCode::KeyS) {
        velocity -= *forward;
    }
    if keyboard.pressed(KeyCode::KeyA) {
        velocity -= *right;
    }
    if keyboard.pressed(KeyCode::KeyD) {
        velocity += *right;
    }
    if keyboard.pressed(KeyCode::KeyQ) {
        velocity -= Vec3::Y;
    }
    if keyboard.pressed(KeyCode::KeyE) {
        velocity += Vec3::Y;
    }

    // Apply movement with speed modifier
    let speed_mult = if keyboard.pressed(KeyCode::ShiftLeft) { 3.0 } else { 1.0 };
    transform.translation += velocity.normalize_or_zero() * controller.speed * speed_mult * time.delta_secs();
}

fn display_fps(
    diagnostics: Res<DiagnosticsStore>,
    config: Res<StressTestConfig>,
    mut query: Query<&mut Text, With<FpsText>>,
) {
    if !config.show_fps {
        return;
    }

    for mut text in &mut query {
        if let Some(fps) = diagnostics.get(&FrameTimeDiagnosticsPlugin::FPS) {
            if let Some(value) = fps.smoothed() {
                **text = format!("FPS: {:.1}", value);
            }
        }
    }
}

fn toggle_fps_display(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut config: ResMut<StressTestConfig>,
    mut query: Query<&mut Visibility, With<FpsText>>,
) {
    if keyboard.just_pressed(KeyCode::F1) {
        config.show_fps = !config.show_fps;
        for mut visibility in &mut query {
            *visibility = if config.show_fps {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
        }
    }
}

fn close_on_esc(mut exit: MessageWriter<bevy::app::AppExit>, keyboard: Res<ButtonInput<KeyCode>>) {
    if keyboard.just_pressed(KeyCode::Escape) {
        exit.write(bevy::app::AppExit::Success);
    }
}
