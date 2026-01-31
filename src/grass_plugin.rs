use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, MeshVertexAttribute, MeshVertexBufferLayoutRef, PrimitiveTopology},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
        VertexFormat,
    },
    shader::ShaderRef,
};

/// Configuration for a grass patch
#[derive(Component, Clone)]
pub struct GrassConfig {
    /// Density of grass blades per unit (blades = density^2)
    pub density: u32,
    /// Base color of grass blades
    pub base_color: Color,
    /// Tip color of grass blades
    pub tip_color: Color,
    /// Speed of wind sway animation
    pub sway_speed: f32,
    /// Intensity of wind sway
    pub sway_intensity: f32,
    /// Random lean factor for natural variation
    pub random_lean: f32,
    /// Width of each grass blade
    pub blade_width: f32,
    /// Height of each grass blade
    pub blade_height: f32,
    /// Size of the grass patch
    pub patch_size: f32,
    /// Whether to spawn a ground plane
    pub spawn_ground: bool,
    /// Enable distance-based culling
    pub lod_culling: bool,
    /// Maximum render distance (blades hidden beyond this)
    pub max_render_distance: f32,
    /// Distance at which LOD starts reducing blade count
    pub lod_start_distance: f32,
    /// Minimum density multiplier at max LOD distance
    pub lod_min_density: f32,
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
            max_render_distance: 150.0,
            lod_start_distance: 30.0,
            lod_min_density: 0.25,
        }
    }
}

/// Marker component for grass entities
#[derive(Component)]
pub struct Grass;

/// Marker component for ground planes under grass
#[derive(Component)]
pub struct GrassGround;

/// Grass plugin that sets up the rendering pipeline
pub struct GrassPlugin;

impl Plugin for GrassPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<GrassMaterial>::default())
            .add_systems(Update, (spawn_grass_system, lod_culling_system));
    }
}

/// GPU material for grass rendering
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
    data2: Vec4, // blade_height, patch_size, max_render_distance, lod_start_distance
}

/// Custom vertex attribute for blade-specific data (position offset and random value)
pub const ATTRIBUTE_BLADE_DATA: MeshVertexAttribute =
    MeshVertexAttribute::new("BladeData", 988540918, VertexFormat::Float32x4);

impl Material for GrassMaterial {
    fn vertex_shader() -> ShaderRef {
        "shaders/grass.wgsl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/grass.wgsl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Opaque
    }

    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // Enable double-sided rendering for grass blades
        descriptor.primitive.cull_mode = None;
        
        // Get vertex buffer layout with our custom attribute
        let vertex_layout = layout.0.get_layout(&[
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            Mesh::ATTRIBUTE_NORMAL.at_shader_location(1),
            Mesh::ATTRIBUTE_UV_0.at_shader_location(2),
            ATTRIBUTE_BLADE_DATA.at_shader_location(3),
        ])?;
        
        descriptor.vertex.buffers = vec![vertex_layout];
        
        Ok(())
    }
}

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
                data2: Vec4::new(
                    config.blade_height,
                    config.patch_size,
                    config.max_render_distance,
                    config.lod_start_distance,
                ),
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
                Transform::from_translation(
                    transform.translation + Vec3::Y * 0.001, // avoid z-fighting
                ),
                GrassGround,
            ));
        }
    }
}

/// Create an optimized grass mesh with per-blade instance data encoded in vertex attributes
fn create_grass_mesh(config: &GrassConfig) -> Mesh {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );

    let grid_size = config.density as i32;
    let num_blades = (grid_size * grid_size) as usize;
    let vertices_per_blade = 5; // Two triangles forming a quad with a tip
    let indices_per_blade = 9; // 3 triangles * 3 indices

    // Pre-allocate with exact capacity for memory efficiency
    let mut positions = Vec::with_capacity(num_blades * vertices_per_blade);
    let mut normals = Vec::with_capacity(num_blades * vertices_per_blade);
    let mut uvs = Vec::with_capacity(num_blades * vertices_per_blade);
    let mut blade_data = Vec::with_capacity(num_blades * vertices_per_blade); // Custom attribute for per-blade data
    let mut indices = Vec::with_capacity(num_blades * indices_per_blade);

    let half_size = config.patch_size * 0.5;
    let spacing = config.patch_size / grid_size as f32;
    let mut vertex_count = 0u32;

    // Generate blade positions with pre-seeded random for consistency
    let mut seed = 12345u64;

    for i in 0..grid_size {
        for j in 0..grid_size {
            // Deterministic pseudo-random for reproducible results
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let rand1 = ((seed >> 32) as f32) / (u32::MAX as f32);
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let rand2 = ((seed >> 32) as f32) / (u32::MAX as f32);
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let rand3 = ((seed >> 32) as f32) / (u32::MAX as f32);

            let x = (i as f32 * spacing - half_size) + (rand1 - 0.5) * spacing * 0.6;
            let z = (j as f32 * spacing - half_size) + (rand2 - 0.5) * spacing * 0.6;
            let blade_rand = rand3; // Random value per blade for shader variation

            // Create a more detailed blade shape (5 vertices for better visual quality)
            // Bottom left, bottom right, middle left, middle right, tip
            let base_verts = [
                ([-1.0, 0.0, 0.0], [0.0, 0.0]),  // Bottom left
                ([1.0, 0.0, 0.0], [1.0, 0.0]),   // Bottom right
                ([-0.7, 0.5, 0.0], [0.15, 0.5]), // Middle left
                ([0.7, 0.5, 0.0], [0.85, 0.5]),  // Middle right
                ([0.0, 1.0, 0.0], [0.5, 1.0]),   // Tip
            ];

            for (local_pos, uv) in &base_verts {
                positions.push([local_pos[0] + x, local_pos[1], local_pos[2] + z]);
                normals.push([0.0, 0.0, 1.0]);
                uvs.push(*uv);
                // Pack blade position and random value for shader use
                blade_data.push([x, z, blade_rand, 0.0]);
            }

            // Indices for 3 triangles forming the blade
            // Triangle 1: bottom left, bottom right, middle right
            indices.push(vertex_count);
            indices.push(vertex_count + 1);
            indices.push(vertex_count + 3);
            // Triangle 2: bottom left, middle right, middle left
            indices.push(vertex_count);
            indices.push(vertex_count + 3);
            indices.push(vertex_count + 2);
            // Triangle 3: middle left, middle right, tip
            indices.push(vertex_count + 2);
            indices.push(vertex_count + 3);
            indices.push(vertex_count + 4);

            vertex_count += vertices_per_blade as u32;
        }
    }

    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    // Custom attribute for blade-specific data (position.xz and random value)
    mesh.insert_attribute(ATTRIBUTE_BLADE_DATA, blade_data);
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

        if distance > config.max_render_distance {
            *visibility = Visibility::Hidden;
        } else {
            *visibility = Visibility::Visible;
        }
    }
}
