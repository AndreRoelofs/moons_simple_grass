use bevy::prelude::*;
use moons_simple_grass::{GrassConfig, GrassPlugin};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Moons Simple Grass".into(),
                present_mode: bevy::window::PresentMode::AutoVsync,
                ..default()
            }),
            ..default()
        }))
        .add_plugins(GrassPlugin)
        .add_systems(Startup, setup)
        .add_systems(Update, close_on_esc)
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(22.0, 18.0, 22.0).looking_at(Vec3::ZERO, Vec3::Y),
        Projection::Perspective(PerspectiveProjection {
            fov: 20.0_f32.to_radians(),
            ..default()
        }),
        AmbientLight {
            color: Color::srgb(0.6, 0.7, 1.0),
            brightness: 400.0,
            affects_lightmapped_meshes: true,
        },
    ));
    // Light
    commands.spawn((
        DirectionalLight {
            illuminance: 10000.0,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.5, 0.5, 0.0)),
    ));

    // Action
    let tile_mesh = meshes.add(Plane3d::default().mesh().size(300.0, 300.0));
    let cube_mesh = meshes.add(Cuboid::from_size(Vec3::splat(1.0)));
    let material = materials.add(StandardMaterial::from(Color::srgb(1.0, 1.0, 1.0)));

    // Ground plane
    commands.spawn((
        Mesh3d(tile_mesh),
        MeshMaterial3d(material.clone()),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));

    // Cubes
    commands.spawn((
        Mesh3d(cube_mesh.clone()),
        MeshMaterial3d(material),
        Transform::from_xyz(-4.0, 0.5, -2.0),
    ));
    commands.spawn((
        Mesh3d(cube_mesh.clone()),
        MeshMaterial3d(materials.add(StandardMaterial::from(Color::srgb(1.0, 0.0, 0.0)))),
        Transform::from_xyz(-6.0, 0.5, 0.0),
    ));
    commands.spawn((
        Mesh3d(cube_mesh.clone()),
        MeshMaterial3d(materials.add(StandardMaterial::from(Color::srgb(0.0, 1.0, 0.0)))),
        Transform::from_xyz(-4.0, 0.5, 0.0),
    ));
    commands.spawn((
        Mesh3d(cube_mesh.clone()),
        MeshMaterial3d(materials.add(StandardMaterial::from(Color::srgb(0.0, 0.0, 1.0)))),
        Transform::from_xyz(-6.0, 0.5, -2.0),
    ));

    //Grassssssss
    commands.spawn((GrassConfig::default(), Transform::from_xyz(0.0, 0.0, 0.0)));
    commands.spawn((
        GrassConfig {
            density: 20,
            base_color: Color::srgb(0.15, 0.5, 0.1),
            tip_color: Color::srgb(0.6, 0.9, 0.3),
            sway_speed: 0.8,
            sway_intensity: 0.6,
            patch_size: 2.0,
            ..Default::default()
        },
        Transform::from_xyz(3.0, 0.0, 0.0),
    ));
    commands.spawn((
        GrassConfig {
            density: 20,
            base_color: Color::srgb(0.15, 0.5, 0.1),
            tip_color: Color::srgb(0.6, 0.9, 0.3),
            sway_speed: 0.8,
            sway_intensity: 0.2,
            patch_size: 2.0,
            ..Default::default()
        },
        Transform::from_xyz(3.0, 0.0, 3.0),
    ));

    commands.spawn((
        GrassConfig {
            density: 15,
            base_color: Color::srgb(0.30, 0.41, 0.83),
            tip_color: Color::srgb(0.85, 0.51, 0.75),
            sway_speed: 0.2,
            sway_intensity: 0.2,
            patch_size: 3.0,
            blade_width: 0.08,

            ..Default::default()
        },
        Transform::from_xyz(3.0, 0.0, -3.0),
    ));

    commands.spawn((
        GrassConfig {
            density: 10,
            base_color: Color::srgb(0.91, 0.68, 0.44),
            tip_color: Color::srgb(0.46, 0.68, 0.44),
            sway_speed: 0.2,
            sway_intensity: 0.2,
            patch_size: 3.0,
            blade_width: 0.13,
            blade_height: 1.2,
            random_lean: 1.0,
            ..Default::default()
        },
        Transform::from_xyz(0.0, 0.0, -3.0),
    ));

    commands.spawn((
        GrassConfig {
            density: 12,
            base_color: Color::srgb(0.4, 0.3, 0.1),
            tip_color: Color::srgb(0.9, 0.8, 0.4),
            blade_height: 2.0,
            blade_width: 0.05,
            sway_speed: 0.3,
            sway_intensity: 0.7,
            patch_size: 2.5,
            ..default()
        },
        Transform::from_xyz(-3.0, 0.0, 6.0),
    ));

    commands.spawn((
        GrassConfig {
            density: 25,
            base_color: Color::srgb(0.05, 0.05, 0.2),
            tip_color: Color::srgb(0.2, 0.8, 0.8),
            blade_height: 0.5,
            blade_width: 0.16,
            sway_speed: 0.1,
            sway_intensity: 0.1,
            patch_size: 3.0,
            ..default()
        },
        Transform::from_xyz(-3.0, 0.0, 3.0),
    ));

    commands.spawn((
        GrassConfig {
            density: 18,
            base_color: Color::srgb(0.5, 0.0, 0.0),
            tip_color: Color::srgb(1.0, 0.5, 0.0),
            sway_speed: 2.0,
            sway_intensity: 1.2,
            random_lean: 0.8,
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 3.0),
    ));

    commands.spawn((
        GrassConfig {
            density: 8,
            base_color: Color::srgb(0.3, 0.25, 0.2),
            tip_color: Color::srgb(0.6, 0.55, 0.4),
            blade_height: 0.8,
            random_lean: 1.5,
            sway_intensity: 0.1,
            ..default()
        },
        Transform::from_xyz(-3.0, 0.0, -3.0),
    ));

    commands.spawn((
        GrassConfig {
            density: 22,
            base_color: Color::srgb(0.2, 0.0, 0.4),
            tip_color: Color::srgb(0.8, 0.2, 1.0),
            blade_width: 0.06,
            blade_height: 1.4,
            sway_speed: 1.5,
            ..default()
        },
        Transform::from_xyz(6.0, 0.0, 0.0),
    ));

    commands.spawn((
        GrassConfig {
            density: 30,
            base_color: Color::srgb(0.02, 0.15, 0.02),
            tip_color: Color::srgb(0.1, 0.3, 0.1),
            blade_height: 0.4,
            blade_width: 0.1,
            sway_intensity: 0.05,
            ..default()
        },
        Transform::from_xyz(6.0, 0.0, 3.0),
    ));

    commands.spawn((
        GrassConfig {
            density: 18,
            base_color: Color::srgb(0.1, 0.2, 0.3),
            tip_color: Color::srgb(0.7, 0.9, 1.0),
            blade_height: 1.8,
            blade_width: 0.04,
            sway_speed: 0.4,
            sway_intensity: 0.6,
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 6.0),
    ));

    commands.spawn((
        GrassConfig {
            density: 12,
            base_color: Color::srgb(0.0, 0.4, 0.2),
            tip_color: Color::srgb(0.2, 0.9, 0.5),
            blade_height: 1.2,
            blade_width: 0.25,
            sway_speed: 1.2,
            sway_intensity: 1.5,
            ..default()
        },
        Transform::from_xyz(3.0, 0.0, 6.0),
    ));

    commands.spawn((
        GrassConfig {
            density: 15,
            base_color: Color::srgb(0.1, 0.1, 0.1),
            tip_color: Color::srgb(1.0, 0.3, 0.0),
            blade_height: 0.7,
            random_lean: 1.2,
            sway_intensity: 0.2,
            ..default()
        },
        Transform::from_xyz(6.0, 0.0, 6.0),
    ));

    commands.spawn((
        GrassConfig {
            density: 25,
            base_color: Color::srgb(0.02, 0.1, 0.02),
            tip_color: Color::srgb(0.1, 0.4, 0.1),
            blade_height: 1.1,
            blade_width: 0.15,
            sway_speed: 0.2,
            sway_intensity: 0.3,
            ..default()
        },
        Transform::from_xyz(-3.0, 0.0, 0.0),
    ));

    commands.spawn((
        GrassConfig {
            density: 20,
            base_color: Color::srgb(0.4, 0.3, 0.1),
            tip_color: Color::srgb(0.8, 0.7, 0.2),
            blade_height: 1.0,
            random_lean: 0.5,
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, -6.0),
    ));

    commands.spawn((
        GrassConfig {
            density: 14,
            base_color: Color::srgb(0.5, 0.8, 0.9),
            tip_color: Color::srgb(1.0, 1.0, 1.0),
            blade_height: 1.9,
            blade_width: 0.22,
            sway_speed: 0.1,
            sway_intensity: 0.1,
            patch_size: 4.0,
            ..default()
        },
        Transform::from_xyz(-3.0, 0.0, -6.0),
    ));
    commands.spawn((
        GrassConfig {
            density: 14,
            base_color: Color::srgb(0.5, 0.8, 0.9),
            tip_color: Color::srgb(1.0, 1.0, 1.0),
            blade_height: 0.6,
            blade_width: 0.12,
            sway_speed: 0.1,
            sway_intensity: 0.1,
            ..default()
        },
        Transform::from_xyz(3.0, 0.0, -6.0),
    ));

    commands.spawn((
        GrassConfig {
            density: 16,
            base_color: Color::srgb(0.3, 0.0, 0.5),
            tip_color: Color::srgb(0.9, 0.1, 0.9),
            blade_height: 1.5,
            sway_speed: 1.8,
            sway_intensity: 0.9,
            ..default()
        },
        Transform::from_xyz(6.0, 0.0, -3.0),
    ));
}

fn close_on_esc(mut exit: MessageWriter<bevy::app::AppExit>, keyboard: Res<ButtonInput<KeyCode>>) {
    if keyboard.just_pressed(KeyCode::Escape) {
        exit.write(bevy::app::AppExit::Success);
    }
}
