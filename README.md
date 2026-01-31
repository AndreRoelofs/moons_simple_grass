# My Simple Grass for Bevy 
<img width="2101" height="1358" alt="image" src="https://github.com/user-attachments/assets/b8a599d5-76b3-4307-ae93-bfc53bb503b9" />

## *!note, its just flat, doesnt work well on curves (yet)*


## Quick start

In Main or Plugin's app add ```.add_plugins(GrassPlugin)```

Then to spawn just do thisL
```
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

```density: 15,``` the density

```base_color: Color::srgb(0.2, 0.6, 0.1),``` color for most of the leaf

```tip_color: Color::srgb(0.5, 0.8, 0.2),``` color for the small tip, adds a nice sublte look

```sway_speed: 0.5,```  how fast it swooshes

```sway_intensity: 0.5,``` how deep it swooshes 

```random_lean: 0.5,``` how much each blade can randomly lean

```blade_width: 0.1,``` how wide each blade is

```blade_height: 1.0,``` how tall each blade is

```patch_size: 1.0,``` the size of the grass block

```spawn_ground: true,``` makes a small plane matching the color of the grass for the floor

```lod_culling: true,``` far distances cull grass for performance

for the image above run ```cargo run --example tiles ``` for a simple 'play ground' 
i just do commands.spawn on mouse click
<img width="984" height="575" alt="image" src="https://github.com/user-attachments/assets/634f87da-7826-4665-a15c-d6c4929a00dd" />
https://www.youtube.com/watch?v=gRaJ5t0wYa4

