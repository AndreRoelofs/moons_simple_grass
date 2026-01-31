use bevy::{
    asset::RenderAssetUsages,
    camera::primitives::Frustum,
    ecs::entity::EntityHashSet,
    math::bounding::BoundingSphere,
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
    /// Chunk size for spatial partitioning (performance optimization)
    pub chunk_size: f32,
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
            chunk_size: 8.0, // Default chunk size for frustum culling
        }
    }
}

/// Marker component for grass entities
#[derive(Component)]
pub struct Grass;

/// Marker component for individual grass chunks (for frustum culling)
#[derive(Component)]
pub struct GrassChunk {
    /// Parent grass entity
    pub parent: Entity,
    /// Chunk position in local space
    pub local_position: Vec3,
    /// Chunk bounding radius for culling
    pub bounding_radius: f32,
}

/// Marker component for ground planes under grass
#[derive(Component)]
pub struct GrassGround;

/// Resource to cache the blade mesh (reused across all instances)
#[derive(Resource)]
#[allow(dead_code)]
struct GrassBladeMesh(Handle<Mesh>);

/// Resource to track grass chunk visibility for efficient updates
#[derive(Resource, Default)]
struct GrassChunkVisibility {
    visible_chunks: EntityHashSet,
}

/// Grass plugin that sets up the rendering pipeline
pub struct GrassPlugin;

impl Plugin for GrassPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<GrassMaterial>::default())
            .init_resource::<GrassChunkVisibility>()
            .add_systems(Startup, setup_blade_mesh)
            .add_systems(
                Update,
                (
                    spawn_grass_system,
                    frustum_cull_grass_chunks,
                    lod_culling_system,
                ),
            );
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

/// Create the shared blade mesh once at startup
fn setup_blade_mesh(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {
    let blade_mesh = create_single_blade_mesh();
    commands.insert_resource(GrassBladeMesh(meshes.add(blade_mesh)));
}

/// Create a single blade mesh (5 vertices) to be instanced
fn create_single_blade_mesh() -> Mesh {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );

    // Single blade vertices
    let positions = vec![
        [-1.0, 0.0, 0.0], // Bottom left
        [1.0, 0.0, 0.0],  // Bottom right
        [-0.7, 0.5, 0.0], // Middle left
        [0.7, 0.5, 0.0],  // Middle right
        [0.0, 1.0, 0.0],  // Tip
    ];

    let normals = vec![
        [0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
    ];

    let uvs = vec![
        [0.0, 0.0],  // Bottom left
        [1.0, 0.0],  // Bottom right
        [0.15, 0.5], // Middle left
        [0.85, 0.5], // Middle right
        [0.5, 1.0],  // Tip
    ];

    // Default blade data (will be overridden per-chunk)
    let blade_data = vec![
        [0.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0, 0.0],
    ];

    // Indices for 3 triangles
    let indices = vec![
        0u32, 1, 3, // Triangle 1
        0, 3, 2, // Triangle 2
        2, 3, 4, // Triangle 3
    ];

    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(ATTRIBUTE_BLADE_DATA, blade_data);
    mesh.insert_indices(Indices::U32(indices));

    mesh
}

fn spawn_grass_system(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<GrassMaterial>>,
    mut standard_materials: ResMut<Assets<StandardMaterial>>,
    query: Query<(Entity, &GrassConfig, &Transform), Added<GrassConfig>>,
) {
    for (entity, config, transform) in query.iter() {
        // For small patches, use the original single-mesh approach
        // For larger patches, use chunked approach for better frustum culling
        let use_chunking = config.patch_size > config.chunk_size;

        if use_chunking {
            spawn_chunked_grass(
                &mut commands,
                &mut meshes,
                &mut materials,
                entity,
                config,
                transform,
            );
        } else {
            spawn_single_mesh_grass(
                &mut commands,
                &mut meshes,
                &mut materials,
                entity,
                config,
            );
        }

        commands.entity(entity).insert(Grass);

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

/// Spawn grass using spatial chunks for large fields (better frustum culling)
fn spawn_chunked_grass(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<GrassMaterial>>,
    parent_entity: Entity,
    config: &GrassConfig,
    parent_transform: &Transform,
) {
    let material = GrassMaterial::from(config);
    let material_handle = materials.add(material);

    let half_size = config.patch_size * 0.5;
    let chunk_size = config.chunk_size;
    let chunks_per_side = (config.patch_size / chunk_size).ceil() as i32;

    // Calculate blades per chunk
    let blades_per_unit = config.density as f32;
    let chunk_blade_count = (blades_per_unit * chunk_size).ceil() as i32;

    for chunk_x in 0..chunks_per_side {
        for chunk_z in 0..chunks_per_side {
            let chunk_offset_x =
                (chunk_x as f32 * chunk_size) - half_size + chunk_size * 0.5;
            let chunk_offset_z =
                (chunk_z as f32 * chunk_size) - half_size + chunk_size * 0.5;

            // Create mesh for this chunk
            let chunk_mesh = create_chunk_grass_mesh(
                config,
                chunk_offset_x,
                chunk_offset_z,
                chunk_size.min(config.patch_size - chunk_x as f32 * chunk_size),
                chunk_size.min(config.patch_size - chunk_z as f32 * chunk_size),
                chunk_blade_count,
                chunk_x as u64 * 1000 + chunk_z as u64, // Seed based on chunk position
            );

            let chunk_local_pos = Vec3::new(chunk_offset_x, 0.0, chunk_offset_z);
            let bounding_radius =
                (chunk_size * 0.5 * std::f32::consts::SQRT_2) + config.blade_height;

            commands.spawn((
                Mesh3d(meshes.add(chunk_mesh)),
                MeshMaterial3d(material_handle.clone()),
                Transform::from_translation(parent_transform.translation),
                GrassChunk {
                    parent: parent_entity,
                    local_position: chunk_local_pos,
                    bounding_radius,
                },
                // Start visible, frustum culling will update
                Visibility::Visible,
            ));
        }
    }
}

/// Create grass mesh for a single chunk
fn create_chunk_grass_mesh(
    _config: &GrassConfig,
    chunk_offset_x: f32,
    chunk_offset_z: f32,
    chunk_width: f32,
    chunk_depth: f32,
    blade_count: i32,
    seed_offset: u64,
) -> Mesh {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );

    let grid_size = blade_count;
    let num_blades = (grid_size * grid_size) as usize;
    let vertices_per_blade = 5;
    let indices_per_blade = 9;

    let mut positions = Vec::with_capacity(num_blades * vertices_per_blade);
    let mut normals = Vec::with_capacity(num_blades * vertices_per_blade);
    let mut uvs = Vec::with_capacity(num_blades * vertices_per_blade);
    let mut blade_data = Vec::with_capacity(num_blades * vertices_per_blade);
    let mut indices = Vec::with_capacity(num_blades * indices_per_blade);

    let half_width = chunk_width * 0.5;
    let half_depth = chunk_depth * 0.5;
    let spacing_x = chunk_width / grid_size as f32;
    let spacing_z = chunk_depth / grid_size as f32;
    let mut vertex_count = 0u32;

    let mut seed = 12345u64.wrapping_add(seed_offset);

    for i in 0..grid_size {
        for j in 0..grid_size {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let rand1 = ((seed >> 32) as f32) / (u32::MAX as f32);
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let rand2 = ((seed >> 32) as f32) / (u32::MAX as f32);
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let rand3 = ((seed >> 32) as f32) / (u32::MAX as f32);

            // Position within chunk, then offset by chunk position
            let local_x = (i as f32 * spacing_x - half_width) + (rand1 - 0.5) * spacing_x * 0.6;
            let local_z = (j as f32 * spacing_z - half_depth) + (rand2 - 0.5) * spacing_z * 0.6;
            let x = chunk_offset_x + local_x;
            let z = chunk_offset_z + local_z;
            let blade_rand = rand3;

            let base_verts = [
                ([-1.0, 0.0, 0.0], [0.0, 0.0]),
                ([1.0, 0.0, 0.0], [1.0, 0.0]),
                ([-0.7, 0.5, 0.0], [0.15, 0.5]),
                ([0.7, 0.5, 0.0], [0.85, 0.5]),
                ([0.0, 1.0, 0.0], [0.5, 1.0]),
            ];

            for (local_pos, uv) in &base_verts {
                positions.push([local_pos[0] + x, local_pos[1], local_pos[2] + z]);
                normals.push([0.0, 0.0, 1.0]);
                uvs.push(*uv);
                blade_data.push([x, z, blade_rand, 0.0]);
            }

            indices.push(vertex_count);
            indices.push(vertex_count + 1);
            indices.push(vertex_count + 3);
            indices.push(vertex_count);
            indices.push(vertex_count + 3);
            indices.push(vertex_count + 2);
            indices.push(vertex_count + 2);
            indices.push(vertex_count + 3);
            indices.push(vertex_count + 4);

            vertex_count += vertices_per_blade as u32;
        }
    }

    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(ATTRIBUTE_BLADE_DATA, blade_data);
    mesh.insert_indices(Indices::U32(indices));

    mesh
}

/// Spawn grass using a single mesh (for smaller patches)
fn spawn_single_mesh_grass(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<GrassMaterial>>,
    entity: Entity,
    config: &GrassConfig,
) {
    let mesh = create_grass_mesh(config);
    let material = GrassMaterial::from(config);

    commands.entity(entity).insert((
        Mesh3d(meshes.add(mesh)),
        MeshMaterial3d(materials.add(material)),
    ));
}

/// Create an optimized grass mesh with per-blade instance data encoded in vertex attributes
fn create_grass_mesh(config: &GrassConfig) -> Mesh {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );

    let grid_size = config.density as i32;
    let num_blades = (grid_size * grid_size) as usize;
    let vertices_per_blade = 5;
    let indices_per_blade = 9;

    // Pre-allocate with exact capacity for memory efficiency
    let mut positions = Vec::with_capacity(num_blades * vertices_per_blade);
    let mut normals = Vec::with_capacity(num_blades * vertices_per_blade);
    let mut uvs = Vec::with_capacity(num_blades * vertices_per_blade);
    let mut blade_data = Vec::with_capacity(num_blades * vertices_per_blade);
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
            let blade_rand = rand3;

            let base_verts = [
                ([-1.0, 0.0, 0.0], [0.0, 0.0]),
                ([1.0, 0.0, 0.0], [1.0, 0.0]),
                ([-0.7, 0.5, 0.0], [0.15, 0.5]),
                ([0.7, 0.5, 0.0], [0.85, 0.5]),
                ([0.0, 1.0, 0.0], [0.5, 1.0]),
            ];

            for (local_pos, uv) in &base_verts {
                positions.push([local_pos[0] + x, local_pos[1], local_pos[2] + z]);
                normals.push([0.0, 0.0, 1.0]);
                uvs.push(*uv);
                blade_data.push([x, z, blade_rand, 0.0]);
            }

            indices.push(vertex_count);
            indices.push(vertex_count + 1);
            indices.push(vertex_count + 3);
            indices.push(vertex_count);
            indices.push(vertex_count + 3);
            indices.push(vertex_count + 2);
            indices.push(vertex_count + 2);
            indices.push(vertex_count + 3);
            indices.push(vertex_count + 4);

            vertex_count += vertices_per_blade as u32;
        }
    }

    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(ATTRIBUTE_BLADE_DATA, blade_data);
    mesh.insert_indices(Indices::U32(indices));

    mesh
}

/// Frustum culling system for grass chunks
fn frustum_cull_grass_chunks(
    camera_query: Query<(&GlobalTransform, &Frustum), With<Camera3d>>,
    mut chunk_query: Query<(&GlobalTransform, &GrassChunk, &mut Visibility)>,
    mut visibility_cache: ResMut<GrassChunkVisibility>,
) {
    let Ok((_camera_transform, frustum)) = camera_query.single() else {
        return;
    };

    visibility_cache.visible_chunks.clear();

    for (chunk_transform, chunk, mut visibility) in chunk_query.iter_mut() {
        // Calculate world-space bounding sphere for the chunk
        let chunk_world_pos =
            chunk_transform.translation() + chunk.local_position;

        let bounding_sphere = BoundingSphere::new(chunk_world_pos, chunk.bounding_radius);

        // Check if chunk is within frustum
        let is_visible = frustum_intersects_sphere(frustum, &bounding_sphere);

        *visibility = if is_visible {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}

/// Check if a bounding sphere intersects with the camera frustum
fn frustum_intersects_sphere(frustum: &Frustum, sphere: &BoundingSphere) -> bool {
    // Check against each frustum plane using the BoundingSphere directly
    let center = sphere.center;
    let radius = sphere.radius();

    for half_space in &frustum.half_spaces {
        let distance = half_space.normal_d().dot(center.extend(1.0));
        if distance < -radius {
            return false;
        }
    }
    true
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
