use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderRef};
use bevy::sprite::{Material2d, Material2dPlugin};

/// A simple custom 2D material to demonstrate shader loading.
/// The shader file lives at `assets/shaders/tint.wgsl`.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct TintMaterial {
    #[uniform(0)]
    pub color: LinearRgba,
    #[texture(1)]
    #[sampler(2)]
    pub texture: Handle<Image>,
}

impl Material2d for TintMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/tint.wgsl".into()
    }
}

/// Marker for entities that belong to a sprite batch we spawned.
#[derive(Component)]
pub struct BatchSprite;

/// Resource tracking a spawned batch so it can be unloaded/despawned easily.
#[derive(Resource, Default)]
pub struct SpriteBatchState {
    pub spawned: bool,
    pub entities: Vec<Entity>,
}

pub struct SpriteBatchPlugin;

impl Plugin for SpriteBatchPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(Material2dPlugin::<TintMaterial>::default())
            .init_resource::<SpriteBatchState>()
            .add_systems(Update, (spawn_batch_on_key, unload_batch_on_key));
    }
}

/// Press B to spawn a simple sprite batch (many sprites sharing one texture).
/// This demonstrates "spritebatch" style rendering: one texture, many instances.
/// Bevy batches compatible 2D sprites automatically.
fn spawn_batch_on_key(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    assets: Res<crate::assets_loader::GameAssets>,
    mut state: ResMut<SpriteBatchState>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<TintMaterial>>,
) {
    if !keys.just_pressed(KeyCode::KeyB) || state.spawned {
        return;
    }

    let Some(texture) = assets.player_texture.clone() else {
        warn!("Player texture not loaded yet (assets/images/player.png).");
        return;
    };

    // --- Sprite batch: many sprites sharing the same texture handle ---
    let mut entities = Vec::new();
    let spacing = 48.0;
    let cols = 20;
    let rows = 10;
    let origin = Vec2::new(-((cols as f32 - 1.0) * spacing) / 2.0, -((rows as f32 - 1.0) * spacing) / 2.0);

    for y in 0..rows {
        for x in 0..cols {
            let pos = origin + Vec2::new(x as f32 * spacing, y as f32 * spacing);
            let e = commands
                .spawn((
                    Sprite::from_image(texture.clone()),
                    Transform::from_xyz(pos.x, pos.y, 0.0),
                    BatchSprite,
                    Name::new("BatchSprite"),
                ))
                .id();
            entities.push(e);
        }
    }

    // --- Shader/material example: one tinted quad using a custom WGSL shader ---
    let quad = meshes.add(Rectangle::new(128.0, 128.0));
    let material = materials.add(TintMaterial {
        color: LinearRgba::new(0.2, 0.8, 1.0, 1.0),
        texture: texture.clone(),
    });

    let shader_entity = commands
        .spawn((
            Mesh2d(quad),
            MeshMaterial2d(material.clone()),
            Transform::from_xyz(0.0, 220.0, 1.0),
            Name::new("ShaderQuad"),
            BatchSprite,
        ))
        .id();
    entities.push(shader_entity);

    // Store material handle so it can be unloaded explicitly if desired.
    // (GameAssets can also hold it; shown here for locality.)
    commands.insert_resource(LoadedBatchMaterial(material));

    state.entities = entities;
    state.spawned = true;
    info!("Spawned sprite batch ({} entities). Press U to unload.", state.entities.len());
}

/// Holds the material handle for the demo so it stays alive until unloaded.
#[derive(Resource)]
pub struct LoadedBatchMaterial(pub Handle<TintMaterial>);

/// Press U to unload/despawn the batch and drop material handle.
fn unload_batch_on_key(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    mut state: ResMut<SpriteBatchState>,
) {
    if !keys.just_pressed(KeyCode::KeyU) || !state.spawned {
        return;
    }

    for e in state.entities.drain(..) {
        if let Some(entity) = commands.get_entity(e) {
            entity.despawn_recursive();
        }
    }
    commands.remove_resource::<LoadedBatchMaterial>();
    state.spawned = false;
    info!("Sprite batch unloaded.");
}

