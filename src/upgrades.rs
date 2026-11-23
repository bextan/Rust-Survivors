use bevy::prelude::*;
use rand::seq::SliceRandom;

use crate::game::GameState;
use crate::player::Player;
use crate::weapons::WeaponStats;
use crate::xp::PlayerLevel;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Upgrade {
    Damage,
    FireRate,
    MultiShot,
    MoveSpeed,
    MaxHealth,
    Magnet,
    Aura,
}

const ALL_UPGRADES: [Upgrade; 7] = [
    Upgrade::Damage,
    Upgrade::FireRate,
    Upgrade::MultiShot,
    Upgrade::MoveSpeed,
    Upgrade::MaxHealth,
    Upgrade::Magnet,
    Upgrade::Aura,
];

impl Upgrade {
    fn description(&self) -> &'static str {
        match self {
            Upgrade::Damage => "Sharper Bullets: +25% damage",
            Upgrade::FireRate => "Quick Hands: shoot 15% faster",
            Upgrade::MultiShot => "Multishot: +1 projectile",
            Upgrade::MoveSpeed => "Boots: +10% move speed",
            Upgrade::MaxHealth => "Big Heart: +20 max HP and full heal",
            Upgrade::Magnet => "Magnet: pick up xp from further away",
            Upgrade::Aura => "Holy Aura: damage enemies close to you",
        }
    }
}

/// The 3 upgrades shown on the current level up screen
#[derive(Resource, Default)]
struct UpgradeChoices(Vec<Upgrade>);

#[derive(Component)]
struct LevelUpUi;

pub struct UpgradesPlugin;

impl Plugin for UpgradesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<UpgradeChoices>()
            .add_systems(OnEnter(GameState::LevelUp), show_level_up_screen)
            .add_systems(OnExit(GameState::LevelUp), hide_level_up_screen)
            .add_systems(Update, pick_upgrade.run_if(in_state(GameState::LevelUp)));
    }
}

fn show_level_up_screen(
    mut commands: Commands,
    mut choices: ResMut<UpgradeChoices>,
    level: Res<PlayerLevel>,
) {
    // pick 3 random different upgrades
    let mut options = ALL_UPGRADES.to_vec();
    options.shuffle(&mut rand::thread_rng());
    options.truncate(3);
    choices.0 = options.clone();

    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                position_type: PositionType::Absolute,
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(14.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.7)),
            LevelUpUi,
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new(format!("LEVEL UP!  (level {})", level.level)),
                TextFont {
                    font_size: 52.0,
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.85, 0.2)),
            ));
            parent.spawn((
                Text::new("Press 1, 2 or 3 to choose:"),
                TextFont {
                    font_size: 24.0,
                    ..default()
                },
            ));

            for (i, upgrade) in options.iter().enumerate() {
                parent
                    .spawn((
                        Node {
                            width: Val::Px(520.0),
                            padding: UiRect::all(Val::Px(14.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.18, 0.18, 0.28)),
                    ))
                    .with_children(|card| {
                        card.spawn((
                            Text::new(format!("[{}]  {}", i + 1, upgrade.description())),
                            TextFont {
                                font_size: 24.0,
                                ..default()
                            },
                        ));
                    });
            }
        });
}

fn hide_level_up_screen(mut commands: Commands, query: Query<Entity, With<LevelUpUi>>) {
    for entity in query.iter() {
        commands.entity(entity).despawn_recursive();
    }
}

fn pick_upgrade(
    keyboard: Res<ButtonInput<KeyCode>>,
    choices: Res<UpgradeChoices>,
    mut stats: ResMut<WeaponStats>,
    mut player_query: Query<&mut Player>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    let keys = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3];

    for (i, key) in keys.iter().enumerate() {
        if !keyboard.just_pressed(*key) {
            continue;
        }
        let Some(upgrade) = choices.0.get(i) else {
            continue;
        };
        let Ok(mut player) = player_query.get_single_mut() else {
            return;
        };

        apply_upgrade(*upgrade, &mut stats, &mut player);
        info!("picked upgrade {:?}", upgrade);
        next_state.set(GameState::Playing);
        return;
    }
}

fn apply_upgrade(upgrade: Upgrade, stats: &mut WeaponStats, player: &mut Player) {
    match upgrade {
        Upgrade::Damage => stats.damage *= 1.25,
        Upgrade::FireRate => stats.fire_cooldown = (stats.fire_cooldown * 0.85).max(0.15),
        Upgrade::MultiShot => stats.projectile_count += 1,
        Upgrade::MoveSpeed => player.speed *= 1.1,
        Upgrade::MaxHealth => {
            player.max_health += 20.0;
            player.health = player.max_health;
        }
        Upgrade::Magnet => player.pickup_radius *= 1.3,
        Upgrade::Aura => stats.aura_level += 1,
    }
}
