use bevy::prelude::*;

use crate::game::{GameEntity, GameState, GameStats};
use crate::player::Player;
use crate::xp::PlayerLevel;

#[derive(Component)]
struct MenuUi;

/// Which value a HUD text shows
#[derive(Component)]
enum HudText {
    Health,
    Level,
    Kills,
    Time,
}

/// Bars that fill up depending on a value
#[derive(Component)]
enum HudBar {
    Health,
    Xp,
}

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Menu), spawn_menu)
            .add_systems(OnExit(GameState::Menu), (despawn_menu, spawn_hud))
            .add_systems(OnEnter(GameState::GameOver), spawn_game_over_screen)
            .add_systems(
                Update,
                (
                    start_game.run_if(in_state(GameState::Menu)),
                    back_to_menu.run_if(in_state(GameState::GameOver)),
                    update_hud,
                ),
            );
    }
}

pub fn format_time(seconds: f32) -> String {
    let total = seconds as u32;
    format!("{:02}:{:02}", total / 60, total % 60)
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

fn text(value: impl Into<String>, size: f32, color: Color) -> (Text, TextFont, TextColor) {
    (
        Text::new(value),
        TextFont {
            font_size: size,
            ..default()
        },
        TextColor(color),
    )
}

// ------------------------------------------------------------------ menu

fn spawn_menu(mut commands: Commands) {
    commands
        .spawn((centered_column(), MenuUi))
        .with_children(|parent| {
            parent.spawn(text("RUSTY SURVIVORS", 72.0, Color::srgb(0.9, 0.25, 0.2)));
            parent.spawn(text("Survive as long as you can!", 28.0, Color::WHITE));
            parent.spawn((
                text(
                    "WASD / Arrows - move\nWeapons fire automatically\n1 / 2 / 3 - pick upgrade on level up",
                    22.0,
                    Color::srgb(0.7, 0.7, 0.7),
                ),
                TextLayout::new_with_justify(JustifyText::Center),
            ));
            parent.spawn(text("Press SPACE to start", 32.0, Color::srgb(1.0, 0.85, 0.2)));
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

// ------------------------------------------------------------------ hud

fn spawn_hud(mut commands: Commands) {
    // xp bar along the top of the screen
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Px(12.0),
                ..default()
            },
            BackgroundColor(Color::srgb(0.1, 0.1, 0.2)),
            GameEntity,
        ))
        .with_children(|parent| {
            parent.spawn((
                Node {
                    width: Val::Percent(0.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.3, 0.6, 1.0)),
                HudBar::Xp,
            ));
        });

    // health bar + stats in the top left corner
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(22.0),
                left: Val::Px(14.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(4.0),
                ..default()
            },
            GameEntity,
        ))
        .with_children(|parent| {
            parent
                .spawn((
                    Node {
                        width: Val::Px(200.0),
                        height: Val::Px(16.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.25, 0.05, 0.05)),
                ))
                .with_children(|bar| {
                    bar.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.85, 0.15, 0.15)),
                        HudBar::Health,
                    ));
                });
            parent.spawn((text("", 20.0, Color::WHITE), HudText::Health));
            parent.spawn((text("", 20.0, Color::srgb(0.6, 0.8, 1.0)), HudText::Level));
            parent.spawn((text("", 20.0, Color::WHITE), HudText::Kills));
        });

    // timer in the middle
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(20.0),
                width: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                ..default()
            },
            GameEntity,
        ))
        .with_children(|parent| {
            parent.spawn((text("00:00", 36.0, Color::WHITE), HudText::Time));
        });
}

fn update_hud(
    stats: Res<GameStats>,
    level: Res<PlayerLevel>,
    player_query: Query<&Player>,
    mut texts: Query<(&mut Text, &HudText)>,
    mut bars: Query<(&mut Node, &HudBar)>,
) {
    // no player = we are in the menu
    let Ok(player) = player_query.get_single() else {
        return;
    };

    for (mut text, kind) in texts.iter_mut() {
        text.0 = match kind {
            HudText::Health => format!("HP: {:.0} / {:.0}", player.health.max(0.0), player.max_health),
            HudText::Level => format!("Level {}", level.level),
            HudText::Kills => format!("Kills: {}", stats.kills),
            HudText::Time => format_time(stats.time_survived),
        };
    }

    for (mut node, kind) in bars.iter_mut() {
        let fraction = match kind {
            HudBar::Health => player.health / player.max_health,
            HudBar::Xp => level.xp as f32 / level.xp_to_next as f32,
        };
        node.width = Val::Percent(fraction.clamp(0.0, 1.0) * 100.0);
    }
}

// ------------------------------------------------------------------ game over

fn spawn_game_over_screen(mut commands: Commands, stats: Res<GameStats>, level: Res<PlayerLevel>) {
    commands
        .spawn((
            centered_column(),
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.75)),
            GameEntity,
        ))
        .with_children(|parent| {
            parent.spawn(text("GAME OVER", 80.0, Color::srgb(0.9, 0.2, 0.2)));
            parent.spawn(text(
                format!("You survived {}", format_time(stats.time_survived)),
                32.0,
                Color::WHITE,
            ));
            parent.spawn(text(
                format!("Kills: {}    Level: {}", stats.kills, level.level),
                26.0,
                Color::srgb(0.8, 0.8, 0.8),
            ));
            parent.spawn(text("Press ENTER to go back to menu", 26.0, Color::srgb(1.0, 0.85, 0.2)));
        });
}

fn back_to_menu(keyboard: Res<ButtonInput<KeyCode>>, mut next_state: ResMut<NextState<GameState>>) {
    if keyboard.just_pressed(KeyCode::Enter) {
        next_state.set(GameState::Menu);
    }
}
