# My Simple Grass for Bevy 
<img width="2101" height="1358" alt="image" src="https://github.com/user-attachments/assets/b8a599d5-76b3-4307-ae93-bfc53bb503b9" />

## *!note, its just flat, doesnt work well on curves (yet)*


## Quick start

In Main or Plugin's app add `.add_plugins(GrassPlugin)`

Then to spawn just do this:
```rust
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
```

## Parameters and defaults:

| Parameter | Default | Description |
|-----------|---------|-------------|
| `density` | `15` | Number of blades per axis (total = density²) |
| `base_color` | `Color::srgb(0.2, 0.6, 0.1)` | Color for most of the blade |
| `tip_color` | `Color::srgb(0.5, 0.8, 0.2)` | Color for the tip, adds subtle variation |
| `sway_speed` | `0.5` | Wind animation speed |
| `sway_intensity` | `0.5` | Wind sway depth |
| `random_lean` | `0.5` | Per-blade random lean amount |
| `blade_width` | `0.1` | Width of each blade |
| `blade_height` | `1.0` | Height of each blade |
| `patch_size` | `1.0` | Size of the grass patch |
| `spawn_ground` | `true` | Spawn a ground plane under grass |
| `lod_culling` | `true` | Enable distance-based culling |
| `max_render_distance` | `150.0` | Distance at which grass is hidden |
| `lod_start_distance` | `30.0` | Distance at which LOD starts |
| `lod_min_density` | `0.25` | Minimum density at max LOD |
| `chunk_size` | `8.0` | Chunk size for spatial partitioning (performance) |

## Performance Optimizations

This plugin is optimized for large grass fields with the following features:

### Spatial Chunking System
- **Automatic chunk splitting**: Large patches are automatically divided into smaller chunks for efficient culling
- **Frustum culling per chunk**: Only chunks visible to the camera are rendered
- **Configurable chunk size**: Adjust `chunk_size` to balance culling granularity vs. draw call overhead

### GPU-Based LOD System
- **Distance-based blade culling**: Blades are progressively culled based on distance from camera
- **Height scaling**: Distant blades are rendered shorter for performance
- **Per-blade random culling**: Uses per-blade random values for natural-looking density reduction
- **Early-out optimization**: Culled blades skip expensive shader calculations entirely

### Optimized Mesh Structure
- **5-vertex blade geometry**: Better visual quality with tapered blade shape
- **Per-blade data in vertex attributes**: Blade position and random values encoded for GPU processing
- **Pre-allocated buffers**: Exact capacity allocation to minimize memory overhead

### Shader Optimizations
- **Distance-based calculation simplification**: Reduces computation for distant blades
- **Multi-frequency wind**: Natural-looking wind animation with primary and secondary waves
- **Optimized hash functions**: Faster per-blade randomization
- **View-dependent width expansion**: Billboarding effect prevents thin blades at grazing angles
- **Distance-based normal blending**: Simplifies lighting calculations at distance
- **Subsurface scattering approximation**: Realistic translucent grass appearance

## Performance Tips for Large Fields

1. **Adjust chunk size** for your use case:
   ```rust
   GrassConfig {
       chunk_size: 4.0,  // Smaller chunks = more granular culling but more draw calls
       ..default()
   }
   ```

2. **Adjust LOD distances** based on your scene:
   ```rust
   GrassConfig {
       max_render_distance: 100.0,  // Reduce for better performance
       lod_start_distance: 20.0,    // Start LOD earlier
       ..default()
   }
   ```
   
3. **Lower density for background grass**:
   ```rust
   GrassConfig {
       density: 8,  // Lower density for distant patches
       ..default()
   }
   ```

4. **Use large patches** - the plugin will automatically split them into chunks:
   ```rust
   GrassConfig {
       patch_size: 50.0,  // Large field - automatically chunked
       chunk_size: 8.0,   // Each chunk is 8x8 units
       ..default()
   }
   ```

## Example

Run the tiles example:
```bash
cargo run --example tiles
```

<img width="984" height="575" alt="image" src="https://github.com/user-attachments/assets/634f87da-7826-4665-a15c-d6c4929a00dd" />

https://www.youtube.com/watch?v=gRaJ5t0wYa4
