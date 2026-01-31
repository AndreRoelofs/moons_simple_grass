#import bevy_pbr::mesh_functions
#import bevy_pbr::view_transformations::position_world_to_clip
#import bevy_pbr::forward_io::VertexOutput
#import bevy_pbr::mesh_view_bindings::{view, globals}

struct GrassMaterial {
    color: vec4<f32>,
    tip_color: vec4<f32>,
}

struct GrassConfigData {
    data: vec4<f32>,   // x=sway_speed, y=sway_intensity, z=random_lean, w=blade_width
    data2: vec4<f32>,  // x=blade_height, y=patch_size, z=max_render_distance, w=lod_start_distance
}

@group(3) @binding(0)
var<uniform> material: GrassMaterial;

@group(3) @binding(1)
var<uniform> config: GrassConfigData;

// Fast hash function for per-blade randomization
// Optimized for GPU: fewer operations, good distribution
fn hash12(p: vec2f) -> f32 {
    var p3 = fract(vec3f(p.xyx) * 0.1031);
    p3 = p3 + dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

// Optimized wind function - reduced trigonometric calls
fn wind_offset(world_pos: vec2f, time: f32, sway_speed: f32, sway_intensity: f32) -> vec2f {
    // Combined wind calculation with fewer sin calls
    let phase1 = time * sway_speed + (world_pos.x + world_pos.y) * 0.3;
    let phase2 = time * sway_speed * 0.7 + (world_pos.x * 0.5 - world_pos.y * 0.3) * 0.5;
    
    // Use single sin computation and derive variations
    let sin1 = sin(phase1);
    let sin2 = sin(phase2) * 0.3;
    
    let wind_x = (sin1 + sin2) * sway_intensity;
    let wind_z = (sin1 * 0.6 + sin2 * 0.4) * sway_intensity * 0.7;
    return vec2f(wind_x, wind_z);
}

@vertex 
fn vertex(
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) blade_data: vec4<f32>, // x=blade_x, y=blade_z, z=rand, w=unused
) -> VertexOutput {
    var out: VertexOutput;
    
    let world_from_local = mesh_functions::get_world_from_local(instance_index);
    
    // Extract blade data
    let blade_offset_x = blade_data.x;
    let blade_offset_z = blade_data.y;
    let blade_rand = blade_data.z;
    
    // Blade world position (base of the blade)
    let blade_world_pos = vec3<f32>(blade_offset_x, 0.0, blade_offset_z);
    
    // Get config values - cache in locals for performance
    let blade_width = config.data.w;
    let blade_height = config.data2.x;
    let max_render_distance = config.data2.z;
    let lod_start_distance = config.data2.w;
    let sway_speed = config.data.x;
    let sway_intensity = config.data.y;
    let random_lean = config.data.z;
    
    // Calculate world position of blade base for distance check
    let blade_world_temp = mesh_functions::mesh_position_local_to_world(
        world_from_local,
        vec4<f32>(blade_world_pos, 1.0)
    );
    
    // Distance-based LOD: calculate distance squared first (cheaper than sqrt)
    let delta = view.world_position - blade_world_temp.xyz;
    let view_distance_sq = dot(delta, delta);
    let max_dist_sq = max_render_distance * max_render_distance;
    
    // Early culling check using squared distance
    let view_distance = sqrt(view_distance_sq);
    
    // LOD factor: 1.0 at close range, fading to 0.0 at max distance
    let lod_factor = 1.0 - smoothstep(lod_start_distance, max_render_distance, view_distance);
    
    // Per-blade culling: use blade random to cull some blades at distance
    // Progressive culling: more aggressive at greater distances
    let cull_threshold = (1.0 - lod_factor) * 0.8;
    let should_cull = blade_rand < cull_threshold;
    
    // Height percent for this vertex (0 at base, 1 at tip)
    let height_percent = uv.y;
    
    // OPTIMIZATION: Skip expensive calculations for culled blades
    if should_cull {
        // Degenerate triangle - all vertices at origin
        out.position = vec4<f32>(0.0, 0.0, 0.0, 1.0);
        out.world_position = vec4<f32>(0.0, 0.0, 0.0, 1.0);
        out.world_normal = vec3<f32>(0.0, 1.0, 0.0);
        out.uv = uv;
        return out;
    }
    
    // Per-blade random rotation angle
    let random_angle = blade_rand * 6.28318530718; // 2 * PI
    let c = cos(random_angle);
    let s = sin(random_angle);
    
    // Determine local X position based on UV (left edge, right edge, or center)
    var local_x: f32;
    if uv.x < 0.2 {
        local_x = -blade_width * 0.5;
    } else if uv.x > 0.8 {
        local_x = blade_width * 0.5;
    } else {
        // Middle vertices are narrower (tapered blade)
        local_x = (uv.x - 0.5) * blade_width * 0.7;
    }
    
    // Distance-based simplification: reduce calculations at distance
    let detail_factor = saturate(1.0 - (view_distance - lod_start_distance) / (max_render_distance - lod_start_distance));
    
    // Wind animation - simplified at distance
    let time = globals.time;
    var wind_sway: f32;
    var wind_sway_z: f32;
    
    if detail_factor > 0.3 {
        let wind = wind_offset(blade_world_temp.xz, time, sway_speed, sway_intensity);
        wind_sway = wind.x * height_percent;
        wind_sway_z = wind.y * height_percent;
    } else {
        // Simplified wind at distance
        let simple_wind = sin(time * sway_speed + blade_world_temp.x * 0.3) * sway_intensity;
        wind_sway = simple_wind * height_percent;
        wind_sway_z = simple_wind * 0.5 * height_percent;
    }
    
    // Random lean based on blade hash
    let lean_hash = hash12(blade_world_pos.xz * 17.31);
    let random_lean_amount = (lean_hash - 0.5) * 2.0 * random_lean;
    let curve_amount = random_lean_amount * (height_percent * height_percent) + wind_sway;
    
    // View-dependent width expansion (billboarding effect) - simplified at distance
    var width_expansion = 1.0;
    if detail_factor > 0.5 {
        let view_dir = normalize(delta);
        let blade_normal = vec3<f32>(s, 0.0, c);
        let dot_view = abs(dot(view_dir, blade_normal));
        let thicken = pow(1.0 - dot_view, 4.0) * smoothstep(0.0, 0.15, dot_view);
        width_expansion = 1.0 + thicken * 1.2;
    }
    
    // LOD-based height scaling: blades get shorter at distance
    let height_scale = mix(0.5, 1.0, lod_factor);
    
    // Build local position
    let local_pos = vec3<f32>(
        local_x * width_expansion,
        position.y * blade_height * height_scale,
        curve_amount + wind_sway_z * height_percent
    );
    
    // Rotate around Y axis
    let rotated_local = vec3<f32>(
        local_pos.x * c - local_pos.z * s,
        local_pos.y,
        local_pos.x * s + local_pos.z * c
    );
    
    // Final position
    let final_pos = blade_world_pos + rotated_local;
    
    let world_position = mesh_functions::mesh_position_local_to_world(
        world_from_local,
        vec4<f32>(final_pos, 1.0)
    );
    
    // Normal calculation with distance-based simplification
    var final_normal: vec3<f32>;
    if detail_factor > 0.3 {
        let rotated_normal = vec3<f32>(
            normal.x * c - normal.z * s,
            normal.y,
            normal.x * s + normal.z * c
        );
        
        // Add upward bias for better lighting on grass
        let upward_bias = 0.4;
        let biased_normal = normalize(mix(rotated_normal, vec3<f32>(0.0, 1.0, 0.0), upward_bias));
        
        // Blend to terrain normal at distance
        let terrain_normal = vec3<f32>(0.0, 1.0, 0.0);
        let normal_blend = smoothstep(15.0, 60.0, view_distance);
        final_normal = mix(biased_normal, terrain_normal, normal_blend);
    } else {
        // Simplified normal at distance
        final_normal = vec3<f32>(0.0, 1.0, 0.0);
    }
    
    out.position = position_world_to_clip(world_position.xyz);
    out.world_position = world_position;
    out.world_normal = mesh_functions::mesh_normal_local_to_world(final_normal, instance_index);
    out.uv = uv;

    return out;
}

@fragment
fn fragment(
    in: VertexOutput,
    @builtin(front_facing) is_front: bool
) -> @location(0) vec4<f32> {
    let N = select(-normalize(in.world_normal), normalize(in.world_normal), is_front);
    
    // Color gradient from base to tip with optimized easing
    let t = in.uv.y;
    let ease_t = t * t * t; // Cubic ease-in
    let base_color = mix(material.color.rgb, material.tip_color.rgb, ease_t);
    
    // Ambient occlusion: darker at base (optimized power)
    let ao_t = t * t * (3.0 - 2.0 * t); // Smoothstep approximation
    let ao = mix(0.3, 1.0, ao_t);
    
    // Simple directional lighting
    let light_dir = normalize(vec3<f32>(0.4, 1.0, 0.3));
    let ndotl = max(dot(N, light_dir), 0.0);
    
    // Wrap lighting for softer look
    let wrapped_diffuse = (ndotl + 0.5) * 0.666667; // Optimized: 1/(1+wrap)
    
    // Subsurface scattering approximation for translucent grass
    let view_dir = normalize(view.world_position - in.world_position.xyz);
    let back_light = max(dot(-view_dir, light_dir), 0.0);
    let sss = back_light * back_light * back_light * 0.15 * t; // Cubic instead of pow
    
    // Combine lighting
    let ambient = 0.35 * ao;
    let diffuse = wrapped_diffuse * 0.55 * ao;
    let light_factor = ambient + diffuse + sss;
    
    let final_color = base_color * light_factor;
    
    return vec4<f32>(final_color, 1.0);
}
