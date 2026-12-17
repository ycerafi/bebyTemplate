use bevy::prelude::*;

/// Central place to keep handles to loaded assets.
/// Keeping a strong handle prevents unloading. Dropping it allows unload.
#[derive(Resource, Default)]
pub struct GameAssets {
    // Textures (PNG)
    pub player_texture: Option<Handle<Image>>,
    pub tiles_texture: Option<Handle<Image>>,

    // Fonts
    pub ui_font: Option<Handle<Font>>,

    // Track whether we've requested loads.
    pub loaded: bool,
}

pub struct AssetsPlugin;

impl Plugin for AssetsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GameAssets>()
            .add_systems(Startup, load_core_assets);
    }
}

/// Load core assets at startup. For bigger games, load per-state/per-level instead.
fn load_core_assets(
    asset_server: Res<AssetServer>,
    mut assets: ResMut<GameAssets>,
    mut audio: ResMut<crate::audio::AudioHandles>,
) {
    // PNG images (place files under assets/images/)
    assets.player_texture = Some(asset_server.load("images/player.png"));
    assets.tiles_texture = Some(asset_server.load("images/tiles.png"));

    // Font (place .ttf/.otf under assets/fonts/)
    assets.ui_font = Some(asset_server.load("fonts/FiraSans-Bold.ttf"));

    // Audio (wav/mp3)
    crate::audio::load_audio_handles(&asset_server, &mut audio);

    assets.loaded = true;
    info!("Core asset load requests issued.");
}

/// Unload assets by dropping handles. Call when leaving a level/menu.
/// Assets are freed once no entities/components hold strong handles to them.
pub fn unload_assets(
    assets: &mut GameAssets,
    audio: &mut crate::audio::AudioHandles,
    commands: &mut Commands,
    entities_to_despawn: &[Entity],
) {
    // Despawn entities that use the assets first.
    for &e in entities_to_despawn {
        if let Some(entity) = commands.get_entity(e) {
            entity.despawn_recursive();
        }
    }

    assets.player_texture = None;
    assets.tiles_texture = None;
    assets.ui_font = None;
    assets.loaded = false;

    crate::audio::unload_audio_handles(audio);

    // Optional: force-remove unused assets from memory (advanced).
    // You can use `Assets::<T>::remove_unused()` in a system when appropriate.

    info!("Assets unloaded (handles dropped).");
}
