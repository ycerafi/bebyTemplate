use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// Example save data. Add your own fields.
#[derive(Debug, Clone, Serialize, Deserialize, Resource)]
pub struct SaveData {
    pub player_name: String,
    pub level: u32,
    pub volume: f32,
}

impl Default for SaveData {
    fn default() -> Self {
        Self {
            player_name: "Player".to_string(),
            level: 1,
            volume: 0.8,
        }
    }
}

#[derive(Event)]
pub struct SaveGameEvent;

#[derive(Event)]
pub struct LoadGameEvent;

pub struct SavePlugin;

impl Plugin for SavePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SaveData>()
            .add_event::<SaveGameEvent>()
            .add_event::<LoadGameEvent>()
            .add_systems(Update, (handle_save, handle_load));
    }
}

/// File name used on native platforms.
const SAVE_FILE: &str = "savegame.json";

fn handle_save(mut events: EventReader<SaveGameEvent>, data: Res<SaveData>) {
    for _ in events.read() {
        match to_json(&data) {
            Ok(json) => {
                if let Err(e) = write_save(&json) {
                    error!("Failed to save game: {e}");
                } else {
                    info!("Game saved.");
                }
            }
            Err(e) => error!("Failed to serialize save data: {e}"),
        }
    }
}

fn handle_load(mut events: EventReader<LoadGameEvent>, mut data: ResMut<SaveData>) {
    for _ in events.read() {
        match read_save() {
            Ok(json) => match from_json(&json) {
                Ok(loaded) => {
                    *data = loaded;
                    info!("Game loaded: {:?}", *data);
                }
                Err(e) => error!("Failed to parse save data: {e}"),
            },
            Err(e) => warn!("Failed to read save data: {e}"),
        }
    }
}

fn to_json(data: &SaveData) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(data)
}

fn from_json(json: &str) -> Result<SaveData, serde_json::Error> {
    serde_json::from_str(json)
}

// -------------------------
// Platform-specific storage
// -------------------------

#[cfg(not(target_arch = "wasm32"))]
fn write_save(json: &str) -> Result<(), String> {
    // On desktop this writes next to the executable/current working dir.
    // On Android, prefer an app-private path provided by the platform.
    let path = save_path_native();
    if let Some(parent) = std::path::Path::new(&path).parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(&path, json).map_err(|e| e.to_string())
}

#[cfg(not(target_arch = "wasm32"))]
fn read_save() -> Result<String, String> {
    let path = save_path_native();
    std::fs::read_to_string(path).map_err(|e| e.to_string())
}

#[cfg(not(target_arch = "wasm32"))]
fn save_path_native() -> String {
    // Simple default: current directory. For production, use a proper app data dir.
    // Android: you may pass a path from the Android activity and store it in a resource.
    SAVE_FILE.to_string()
}

#[cfg(target_arch = "wasm32")]
fn write_save(json: &str) -> Result<(), String> {
    let window = web_sys::window().ok_or("No window")?;
    let storage = window
        .local_storage()
        .map_err(|_| "localStorage unavailable")?
        .ok_or("localStorage missing")?;
    storage
        .set_item(SAVE_FILE, json)
        .map_err(|_| "Failed to write localStorage")?;
    Ok(())
}

#[cfg(target_arch = "wasm32")]
fn read_save() -> Result<String, String> {
    let window = web_sys::window().ok_or("No window")?;
    let storage = window
        .local_storage()
        .map_err(|_| "localStorage unavailable")?
        .ok_or("localStorage missing")?;
    storage
        .get_item(SAVE_FILE)
        .map_err(|_| "Failed to read localStorage")?
        .ok_or("No save found".to_string())
}
