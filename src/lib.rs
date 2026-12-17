pub mod assets_loader;
pub mod audio;
pub mod dialog;
pub mod input;
pub mod save;
pub mod spritebatch;

use bevy::asset::AssetMetaCheck;
use bevy::prelude::*;

/// Shared entry point used by desktop, mobile, and web launchers.
pub fn run() {
    let mut app = App::new();

    app.insert_resource(ClearColor(Color::srgb(0.08, 0.09, 0.12)))
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "BebyTemplate".to_string(),
                        // Important for mobile/web: let the platform control sizing.
                        fit_canvas_to_parent: true,
                        prevent_default_event_handling: true,
                        ..default()
                    }),
                    ..default()
                })
                // Make asset paths work the same across platforms.
                .set(AssetPlugin {
                    file_path: "assets".to_string(),
                    meta_check: AssetMetaCheck::Never,
                    ..default()
                }),
        )
        // Game feature plugins.
        .add_plugins((
            input::InputMapPlugin,
            assets_loader::AssetsPlugin,
            audio::GameAudioPlugin,
            dialog::DialogPlugin,
            spritebatch::SpriteBatchPlugin,
            save::SavePlugin,
        ))
        .add_systems(Startup, setup_camera)
        .add_systems(Update, demo_ui_controls);

    app.run();
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

/// Small demo showing how to trigger features from code.
/// Replace/remove this when building your game.
fn demo_ui_controls(
    keys: Res<ButtonInput<KeyCode>>,
    input: Res<input::InputMap>,
    mut audio_events: EventWriter<audio::PlaySfxEvent>,
    mut dialog_events: EventWriter<dialog::ShowDialogEvent>,
    mut save_events: EventWriter<save::SaveGameEvent>,
    mut load_events: EventWriter<save::LoadGameEvent>,
) {
    // Logical action check (mapped in input.rs).
    if input.just_pressed(&keys, input::Action::Confirm) {
        info!("Confirm action pressed (Enter/Space/Gamepad South).");
        audio_events.send(audio::PlaySfxEvent::Click);
        dialog_events.send(dialog::ShowDialogEvent {
            text: "Hello from BebyTemplate!\nThis is a dialog text example.".to_string(),
        });
    }

    if keys.just_pressed(KeyCode::F5) {
        save_events.send(save::SaveGameEvent);
    }
    if keys.just_pressed(KeyCode::F9) {
        load_events.send(save::LoadGameEvent);
    }
}
