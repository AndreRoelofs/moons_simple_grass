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
    data2: vec4<f32>,  // x=blade_height, y=unused, z=unused, w=unused
}

@group(3) @binding(0)
var<uniform> material: GrassMaterial;

@group(3) @binding(1)
var<uniform> config: GrassConfigData;

fn hash12(p: vec2f) -> f32 {
    let b = dot(p, vec2f(12.9898, 78.233));
    return fract(sin(b) * 43758.5453123);
}

@vertex 
fn vertex(
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
) -> VertexOutput {
    var out: VertexOutput;
    
    let world_from_local = mesh_functions::get_world_from_local(instance_index);
    let grassBladeWorldPos = vec3<f32>(position.x, 0.0, position.z);
    
    let blade_width = config.data.w;
    var local_x: f32;
    if uv.x < 0.1 {
        local_x = -blade_width * 0.5;
    } else if uv.x > 0.9 {
        local_x = blade_width * 0.5;
    } else {
        local_x = 0.0;
    }
    
    let perBladeHash = hash12(grassBladeWorldPos.xz);
    let randomAngle = perBladeHash * 2.0 * 3.14159;
    let c = cos(randomAngle);
    let s = sin(randomAngle);

    let heightPercent = uv.y;
    let time = globals.time;
    
    let sway_speed = config.data.x;
    let sway_intensity = config.data.y;
    let random_lean = config.data.z;
    let blade_height = config.data2.x;
    
    let noiseSample = sin(time * sway_speed + (grassBladeWorldPos.x + grassBladeWorldPos.z) * 0.5);
    let windSway = noiseSample * sway_intensity * heightPercent;
    let randomLean = hash12(grassBladeWorldPos.zx) * random_lean;
    let curveAmount = (randomLean * (heightPercent * heightPercent)) + windSway;

    let world_position_temp = mesh_functions::mesh_position_local_to_world(
        world_from_local,
        vec4<f32>(grassBladeWorldPos, 1.0)
    );
    let view_dir = normalize(view.world_position - world_position_temp.xyz);
    let world_face_normal = vec3<f32>(s, 0.0, c);
    let dot_view = abs(dot(view_dir, world_face_normal));
    
    var thicken_factor = pow(1.0 - dot_view, 4.0);
    thicken_factor *= smoothstep(0.0, 0.2, dot_view);
    let width_expansion = 1.0 + (thicken_factor * 1.5);

    let local_pos = vec3<f32>(
        local_x * width_expansion,
        position.y * blade_height,
        curveAmount
    );

    let rotated_local = vec3<f32>(
        local_pos.x * c - local_pos.z * s,
        local_pos.y,
        local_pos.x * s + local_pos.z * c
    );
    
    let final_pos = grassBladeWorldPos + rotated_local;
    
    let world_position = mesh_functions::mesh_position_local_to_world(
        world_from_local,
        vec4<f32>(final_pos, 1.0)
    );
    
    let view_distance = distance(view.world_position, world_position.xyz);
    let terrain_normal = vec3<f32>(0.0, 1.0, 0.0);
    let blend_start = 10.0;
    let blend_end = 50.0;
    let normal_blend_factor = smoothstep(blend_start, blend_end, view_distance);
    
    let rotated_normal = vec3<f32>(
        normal.x * c - normal.z * s,
        normal.y,
        normal.x * s + normal.z * c
    );
    
    let upward_bias = 0.4;
    let biased_normal = normalize(mix(rotated_normal, vec3<f32>(0.0, 1.0, 0.0), upward_bias));
    let final_normal = mix(biased_normal, terrain_normal, normal_blend_factor);
    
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
    let N = normalize(in.world_normal);
    let heightPercent = in.uv.y;
    
    let base_color = mix(
        material.color.rgb,
        material.tip_color.rgb,
        ease_in(heightPercent, 4.0)
    );
    
    let density = 1.0;
    let ao_for_density = mix(1.0, 0.25, density);
    let ao = mix(ao_for_density, 1.0, ease_in(heightPercent, 2.0));
    
    let light_dir = normalize(vec3<f32>(0.3, 1.0, 0.2));
    let diffuse = max(dot(N, light_dir), 0.0);
    
    let ambient = 0.4 * ao;
    let light_factor = ambient + (diffuse * 0.6);
    
    let final_color = base_color * light_factor;
    
    return vec4<f32>(final_color, 1.0);
}

fn ease_in(t: f32, exp: f32) -> f32 {
    return pow(t, exp);
}
