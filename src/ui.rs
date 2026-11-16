use bevy::prelude::*;

use crate::game::GameState;

#[derive(Component)]
struct MenuUi;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Menu), spawn_menu)
            .add_systems(OnExit(GameState::Menu), despawn_menu)
            .add_systems(Update, start_game.run_if(in_state(GameState::Menu)));
    }
}

/// Full screen node that centers everything inside it
fn centered_column() -> Node {
    Node {
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        position_type: PositionType::Absolute,
        flex_direction: FlexDirection::Column,
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        row_gap: Val::Px(16.0),
        ..default()
    }
}

fn spawn_menu(mut commands: Commands) {
    commands
        .spawn((centered_column(), MenuUi))
        .with_children(|parent| {
            parent.spawn((
                Text::new("RUSTY SURVIVORS"),
                TextFont {
                    font_size: 72.0,
                    ..default()
                },
                TextColor(Color::srgb(0.9, 0.25, 0.2)),
            ));
            parent.spawn((
                Text::new("Survive as long as you can!"),
                TextFont {
                    font_size: 28.0,
                    ..default()
                },
            ));
            parent.spawn((
                Text::new("WASD / Arrows - move\nWeapons fire automatically"),
                TextFont {
                    font_size: 22.0,
                    ..default()
                },
                TextColor(Color::srgb(0.7, 0.7, 0.7)),
                TextLayout::new_with_justify(JustifyText::Center),
            ));
            parent.spawn((
                Text::new("Press SPACE to start"),
                TextFont {
                    font_size: 32.0,
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.85, 0.2)),
            ));
        });
}

fn despawn_menu(mut commands: Commands, query: Query<Entity, With<MenuUi>>) {
    for entity in query.iter() {
        commands.entity(entity).despawn_recursive();
    }
}

fn start_game(keyboard: Res<ButtonInput<KeyCode>>, mut next_state: ResMut<NextState<GameState>>) {
    if keyboard.just_pressed(KeyCode::Space) {
        next_state.set(GameState::Playing);
    }
}
