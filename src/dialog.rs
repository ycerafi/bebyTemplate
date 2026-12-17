use bevy::prelude::*;

/// Event to show a dialog box with text.
#[derive(Event)]
pub struct ShowDialogEvent {
    pub text: String,
}

/// Event to hide the current dialog.
#[derive(Event)]
pub struct HideDialogEvent;

#[derive(Component)]
struct DialogRoot;

#[derive(Component)]
struct DialogText;

#[derive(Resource, Default)]
struct DialogState {
    visible: bool,
}

pub struct DialogPlugin;

impl Plugin for DialogPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<DialogState>()
            .add_event::<ShowDialogEvent>()
            .add_event::<HideDialogEvent>()
            // PostStartup so asset load requests have been issued.
            .add_systems(PostStartup, spawn_dialog_ui)
            .add_systems(Update, (handle_show_dialog, handle_hide_dialog, dismiss_on_action));
    }
}

fn spawn_dialog_ui(mut commands: Commands, assets: Res<crate::assets_loader::GameAssets>) {
    // Use the loaded font if available; otherwise Bevy's default font is used.
    let mut text_font = TextFont {
        font_size: 28.0,
        ..default()
    };
    if let Some(font) = assets.ui_font.clone() {
        text_font.font = font;
    }

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(10.0),
                right: Val::Percent(10.0),
                bottom: Val::Px(20.0),
                padding: UiRect::all(Val::Px(16.0)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.8)),
            BorderRadius::all(Val::Px(8.0)),
            DialogRoot,
            Name::new("DialogRoot"),
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new(""),
                text_font,
                TextColor(Color::WHITE),
                DialogText,
            ));
        });
}

fn handle_show_dialog(
    mut events: EventReader<ShowDialogEvent>,
    mut state: ResMut<DialogState>,
    mut root_q: Query<&mut Node, With<DialogRoot>>,
    mut text_q: Query<&mut Text, With<DialogText>>,
) {
    for ev in events.read() {
        state.visible = true;
        for mut node in &mut root_q {
            node.display = Display::Flex;
        }
        for mut text in &mut text_q {
            *text = Text::new(ev.text.clone());
        }
    }
}

fn handle_hide_dialog(
    mut events: EventReader<HideDialogEvent>,
    mut state: ResMut<DialogState>,
    mut root_q: Query<&mut Node, With<DialogRoot>>,
) {
    for _ in events.read() {
        state.visible = false;
        for mut node in &mut root_q {
            node.display = Display::None;
        }
    }
}

/// Allow dismissing the dialog with the Cancel action.
fn dismiss_on_action(
    keys: Res<ButtonInput<KeyCode>>,
    input: Res<crate::input::InputMap>,
    mut state: ResMut<DialogState>,
    mut root_q: Query<&mut Node, With<DialogRoot>>,
) {
    if state.visible && input.just_pressed(&keys, crate::input::Action::Cancel) {
        state.visible = false;
        for mut node in &mut root_q {
            node.display = Display::None;
        }
    }
}
