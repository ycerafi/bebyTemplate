use bevy::prelude::*;
use std::collections::HashMap;

/// Logical actions used by the game. Map these to physical inputs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    Up,
    Down,
    Left,
    Right,
    Confirm,
    Cancel,
    Pause,
}

/// Resource that stores keyboard mappings for logical actions.
/// This lets gameplay code ask for actions instead of hard-coded keys.
#[derive(Resource, Debug)]
pub struct InputMap {
    bindings: HashMap<Action, Vec<KeyCode>>,
}

impl Default for InputMap {
    fn default() -> Self {
        let mut bindings = HashMap::new();
        bindings.insert(Action::Up, vec![KeyCode::KeyW, KeyCode::ArrowUp]);
        bindings.insert(Action::Down, vec![KeyCode::KeyS, KeyCode::ArrowDown]);
        bindings.insert(Action::Left, vec![KeyCode::KeyA, KeyCode::ArrowLeft]);
        bindings.insert(Action::Right, vec![KeyCode::KeyD, KeyCode::ArrowRight]);
        bindings.insert(Action::Confirm, vec![KeyCode::Enter, KeyCode::Space]);
        bindings.insert(Action::Cancel, vec![KeyCode::Escape, KeyCode::Backspace]);
        bindings.insert(Action::Pause, vec![KeyCode::Escape, KeyCode::KeyP]);
        Self { bindings }
    }
}

impl InputMap {
    /// Returns true while any key bound to the action is held.
    pub fn pressed(&self, keys: &ButtonInput<KeyCode>, action: Action) -> bool {
        self.bindings
            .get(&action)
            .map(|list| list.iter().any(|k| keys.pressed(*k)))
            .unwrap_or(false)
    }

    /// Returns true on the frame any key bound to the action was pressed.
    pub fn just_pressed(&self, keys: &ButtonInput<KeyCode>, action: Action) -> bool {
        self.bindings
            .get(&action)
            .map(|list| list.iter().any(|k| keys.just_pressed(*k)))
            .unwrap_or(false)
    }

    /// Returns true on the frame any key bound to the action was released.
    pub fn just_released(&self, keys: &ButtonInput<KeyCode>, action: Action) -> bool {
        self.bindings
            .get(&action)
            .map(|list| list.iter().any(|k| keys.just_released(*k)))
            .unwrap_or(false)
    }

    /// Replace bindings for an action (useful for settings/rebinding screens).
    pub fn rebind(&mut self, action: Action, keys: Vec<KeyCode>) {
        self.bindings.insert(action, keys);
    }

    /// Read current bindings.
    pub fn bindings(&self) -> &HashMap<Action, Vec<KeyCode>> {
        &self.bindings
    }
}

pub struct InputMapPlugin;

impl Plugin for InputMapPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<InputMap>()
            .add_systems(Update, log_movement_example);
    }
}

/// Example system: converts logical movement into a 2D axis.
/// Remove or replace with your player movement system.
fn log_movement_example(keys: Res<ButtonInput<KeyCode>>, input: Res<InputMap>) {
    let mut axis = Vec2::ZERO;
    if input.pressed(&keys, Action::Left) {
        axis.x -= 1.0;
    }
    if input.pressed(&keys, Action::Right) {
        axis.x += 1.0;
    }
    if input.pressed(&keys, Action::Up) {
        axis.y += 1.0;
    }
    if input.pressed(&keys, Action::Down) {
        axis.y -= 1.0;
    }

    if axis != Vec2::ZERO {
        // Use the axis to move your player. Kept as debug to avoid log spam.
        debug!("Movement axis: {}", axis.normalize_or_zero());
    }
}
