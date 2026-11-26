use bevy::prelude::*;
use std::f32::consts::FRAC_PI_4;

use crate::audio::SoundEffect;
use crate::game::{GameEntity, GameState};
use crate::player::Player;

const GEM_SIZE: f32 = 10.0;
const GEM_SPEED: f32 = 450.0;
const COLLECT_DISTANCE: f32 = 20.0;

#[derive(Component)]
pub struct XpGem {
    pub value: u32,
}

#[derive(Resource)]
pub struct PlayerLevel {
    pub level: u32,
    pub xp: u32,
    pub xp_to_next: u32,
}

impl Default for PlayerLevel {
    fn default() -> Self {
        Self {
            level: 1,
            xp: 0,
            xp_to_next: 5,
        }
    }
}

pub struct XpPlugin;

impl Plugin for XpPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerLevel>()
            .add_systems(OnExit(GameState::Menu), reset_level)
            .add_systems(
                Update,
                (collect_gems, check_level_up)
                    .chain()
                    .run_if(in_state(GameState::Playing)),
            );
    }
}

/// Called by the enemy module when an enemy dies
pub fn spawn_xp_gem(commands: &mut Commands, position: Vec2, value: u32) {
    // bigger gems get a different color
    let color = if value >= 5 {
        Color::srgb(1.0, 0.3, 0.9)
    } else if value >= 2 {
        Color::srgb(0.3, 1.0, 0.4)
    } else {
        Color::srgb(0.3, 0.8, 1.0)
    };

    commands.spawn((
        Sprite::from_color(color, Vec2::splat(GEM_SIZE)),
        Transform::from_xyz(position.x, position.y, 2.0).with_rotation(Quat::from_rotation_z(FRAC_PI_4)),
        XpGem { value },
        GameEntity,
    ));
}

fn reset_level(mut level: ResMut<PlayerLevel>) {
    *level = PlayerLevel::default();
}

fn collect_gems(
    mut commands: Commands,
    time: Res<Time>,
    mut level: ResMut<PlayerLevel>,
    player_query: Query<(&Transform, &Player), Without<XpGem>>,
    mut gems: Query<(Entity, &mut Transform, &XpGem)>,
    mut sounds: EventWriter<SoundEffect>,
) {
    let Ok((player_transform, player)) = player_query.get_single() else {
        return;
    };
    let player_pos = player_transform.translation.truncate();
    let mut picked_up = false;

    for (entity, mut transform, gem) in gems.iter_mut() {
        let gem_pos = transform.translation.truncate();
        let distance = player_pos.distance(gem_pos);

        if distance < COLLECT_DISTANCE {
            level.xp += gem.value;
            commands.entity(entity).despawn();
            picked_up = true;
        } else if distance < player.pickup_radius {
            // magnet: gem flies to the player
            let direction = (player_pos - gem_pos).normalize_or_zero();
            transform.translation += (direction * GEM_SPEED * time.delta_secs()).extend(0.0);
        }
    }

    if picked_up {
        sounds.send(SoundEffect::Pickup);
    }
}

fn check_level_up(
    mut level: ResMut<PlayerLevel>,
    mut next_state: ResMut<NextState<GameState>>,
    mut sounds: EventWriter<SoundEffect>,
) {
    if level.xp >= level.xp_to_next {
        level.xp -= level.xp_to_next;
        level.level += 1;
        // every level needs a bit more xp than the one before
        level.xp_to_next = 5 + (level.level - 1) * 5;
        next_state.set(GameState::LevelUp);
        sounds.send(SoundEffect::LevelUp);
    }
}
