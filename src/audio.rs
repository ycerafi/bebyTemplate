use bevy::prelude::*;

/// Events the rest of the game can send to play sounds.
#[derive(Event)]
pub enum PlaySfxEvent {
    Click,
    /// Play a sound from an already-loaded handle.
    Handle(Handle<AudioSource>),
}

#[derive(Event)]
pub struct PlayMusicEvent {
    pub handle: Handle<AudioSource>,
    pub looped: bool,
}

#[derive(Event)]
pub struct StopMusicEvent;

/// Holds loaded audio handles. Dropping handles (or replacing them with None)
/// allows Bevy to unload the audio asset when no longer used.
#[derive(Resource, Default)]
pub struct AudioHandles {
    pub click: Option<Handle<AudioSource>>,
    pub music: Option<Handle<AudioSource>>,
    /// Keep the music entity so we can stop/replace it.
    pub music_entity: Option<Entity>,
}

pub struct GameAudioPlugin;

impl Plugin for GameAudioPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AudioHandles>()
            .add_event::<PlaySfxEvent>()
            .add_event::<PlayMusicEvent>()
            .add_event::<StopMusicEvent>()
            .add_systems(Update, (play_sfx, play_music, stop_music));
    }
}

/// Load audio assets on demand. Call this from startup or when entering a game state.
/// Supports .wav and .mp3 (enabled in Cargo.toml features).
pub fn load_audio_handles(asset_server: &AssetServer, handles: &mut AudioHandles) {
    // Place files at: assets/audio/click.wav and assets/audio/music.mp3
    handles.click = Some(asset_server.load("audio/click.wav"));
    handles.music = Some(asset_server.load("audio/music.mp3"));
}

/// Unload audio by dropping handles. Assets are freed when no strong handles remain.
pub fn unload_audio_handles(handles: &mut AudioHandles) {
    handles.click = None;
    handles.music = None;
}

fn play_sfx(
    mut commands: Commands,
    mut events: EventReader<PlaySfxEvent>,
    handles: Res<AudioHandles>,
) {
    for ev in events.read() {
        let source = match ev {
            PlaySfxEvent::Click => handles.click.clone(),
            PlaySfxEvent::Handle(h) => Some(h.clone()),
        };

        if let Some(source) = source {
            // One-shot sound; entity is despawned automatically when playback finishes.
            commands.spawn((
                AudioPlayer::new(source),
                PlaybackSettings::DESPAWN,
                Name::new("SFX"),
            ));
        } else {
            warn!("SFX requested but audio handle was not loaded.");
        }
    }
}

fn play_music(
    mut commands: Commands,
    mut events: EventReader<PlayMusicEvent>,
    mut handles: ResMut<AudioHandles>,
) {
    for ev in events.read() {
        // Stop previous music if any.
        if let Some(entity) = handles.music_entity.take() {
            commands.entity(entity).despawn_recursive();
        }

        let settings = if ev.looped {
            PlaybackSettings::LOOP
        } else {
            PlaybackSettings::DESPAWN
        };

        let entity = commands
            .spawn((
                AudioPlayer::new(ev.handle.clone()),
                settings,
                Name::new("Music"),
            ))
            .id();
        handles.music_entity = Some(entity);
    }
}

fn stop_music(
    mut commands: Commands,
    mut events: EventReader<StopMusicEvent>,
    mut handles: ResMut<AudioHandles>,
) {
    for _ in events.read() {
        if let Some(entity) = handles.music_entity.take() {
            commands.entity(entity).despawn_recursive();
        }
    }
}
