use bevy::prelude::*;
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};

#[derive(Component, Clone)]
pub struct GrassConfig {
    pub density: u32,
    pub base_color: Color,
    pub tip_color: Color,
    pub sway_speed: f32,
    pub sway_intensity: f32,
    pub random_lean: f32,
    pub blade_width: f32,
    pub blade_height: f32,
    pub patch_size: f32,
    pub spawn_ground: bool,
    pub lod_culling: bool,
}

impl Default for GrassConfig {
    fn default() -> Self {
        Self {
            density: 15,
            base_color: Color::srgb(0.2, 0.6, 0.1),
            tip_color: Color::srgb(0.5, 0.8, 0.2),
            sway_speed: 0.5,
            sway_intensity: 0.5,
            random_lean: 0.5,
            blade_width: 0.1,
            blade_height: 1.0,
            patch_size: 1.0,
            spawn_ground: true,
            lod_culling: true,
        }
    }
}

#[derive(Component)]
pub struct Grass;

#[derive(Component)]
pub struct GrassGround;

pub struct GrassPlugin;

impl Plugin for GrassPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<GrassMaterial>::default())
            .add_systems(Update, (spawn_grass_system, lod_culling_system));
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct GrassMaterial {
    #[uniform(0)]
    colors: GrassColors,
    #[uniform(1)]
    config_data: GrassConfigDataGpu,
}

#[derive(Clone, Copy, ShaderType)]
struct GrassColors {
    color: Vec4,
    tip_color: Vec4,
}

#[derive(Clone, Copy, ShaderType)]
struct GrassConfigDataGpu {
    data: Vec4,  // sway_speed, sway_intensity, random_lean, blade_width
    data2: Vec4, // blade_height, unused, unused, unused
}

impl Material for GrassMaterial {
    fn vertex_shader() -> ShaderRef {
        "shaders/grass.wgsl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/grass.wgsl".into()
    }
}

// Convert to be readable
impl From<&GrassConfig> for GrassMaterial {
    fn from(config: &GrassConfig) -> Self {
        let base = config.base_color.to_srgba();
        let tip = config.tip_color.to_srgba();

        Self {
            colors: GrassColors {
                color: Vec4::new(base.red, base.green, base.blue, base.alpha),
                tip_color: Vec4::new(tip.red, tip.green, tip.blue, tip.alpha),
            },
            config_data: GrassConfigDataGpu {
                data: Vec4::new(
                    config.sway_speed,
                    config.sway_intensity,
                    config.random_lean,
                    config.blade_width,
                ),
                data2: Vec4::new(config.blade_height, 0.0, 0.0, 0.0),
            },
        }
    }
}

fn spawn_grass_system(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<GrassMaterial>>,
    mut standard_materials: ResMut<Assets<StandardMaterial>>,
    query: Query<(Entity, &GrassConfig, &Transform), Added<GrassConfig>>,
) {
    for (entity, config, transform) in query.iter() {
        let mesh = create_grass_mesh(config);
        let material = GrassMaterial::from(config);

        commands.entity(entity).insert((
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(materials.add(material)),
            Grass,
        ));

        if config.spawn_ground {
            commands.spawn((
                Mesh3d(
                    meshes.add(
                        Plane3d::default()
                            .mesh()
                            .size(config.patch_size, config.patch_size),
                    ),
                ),
                MeshMaterial3d(standard_materials.add(StandardMaterial {
                    base_color: config.base_color,
                    perceptual_roughness: 0.9,
                    ..default()
                })),
                Transform::from_translation(transform.translation)
                    .with_translation(transform.translation + Vec3::Y * 0.001),
                GrassGround,
            ));
        }
    }
}

fn create_grass_mesh(config: &GrassConfig) -> Mesh {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );

    let base_width = config.blade_width;
    let height = config.blade_height;

    let base_positions = vec![
        [-base_width, 0.0, 0.0],
        [base_width, 0.0, 0.0],
        [0.0, height, 0.0],
    ];

    let base_uvs = vec![[0.0, 0.0], [1.0, 0.0], [0.5, 1.0]];
    let base_normals = vec![[0.0, 0.0, 1.0], [0.0, 0.0, 1.0], [0.0, 0.0, 1.0]];

    let num_blades = config.density.pow(2) as usize;
    let mut positions = Vec::with_capacity(num_blades * 3);
    let mut normals = Vec::with_capacity(num_blades * 3);
    let mut uvs = Vec::with_capacity(num_blades * 3);
    let mut indices = Vec::with_capacity(num_blades * 3);
    let mut vertex_count = 0u32;
    let grid_size = config.density as i32;
    let half_size = config.patch_size * 0.5;
    let spacing = config.patch_size / grid_size as f32;

    for i in 0..grid_size {
        for j in 0..grid_size {
            let x =
                (i as f32 * spacing - half_size) + fastrand_range(-spacing * 0.3, spacing * 0.3);
            let z =
                (j as f32 * spacing - half_size) + fastrand_range(-spacing * 0.3, spacing * 0.3);

            for &pos in &base_positions {
                positions.push([pos[0] + x, pos[1], pos[2] + z]);
            }
            normals.extend_from_slice(&base_normals);
            uvs.extend_from_slice(&base_uvs);
            indices.push(vertex_count);
            indices.push(vertex_count + 1);
            indices.push(vertex_count + 2);
            vertex_count += 3;
        }
    }

    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));

    mesh
}
fn lod_culling_system(
    camera_query: Query<&Transform, With<Camera3d>>,
    mut grass_query: Query<(&Transform, &mut Visibility, &GrassConfig), With<Grass>>,
) {
    let Ok(camera_transform) = camera_query.single() else {
        return;
    };

    for (grass_transform, mut visibility, config) in grass_query.iter_mut() {
        if !config.lod_culling {
            *visibility = Visibility::Visible;
            continue;
        }

        let distance = camera_transform
            .translation
            .distance(grass_transform.translation);
        if distance > 150.0 {
            *visibility = Visibility::Hidden;
        } else {
            *visibility = Visibility::Visible;
        }
    }
}

fn fastrand_range(min: f32, max: f32) -> f32 {
    min + (max - min) * fastrand::f32()
}
