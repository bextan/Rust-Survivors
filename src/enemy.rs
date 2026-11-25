use bevy::prelude::*;
use rand::Rng;
use std::f32::consts::TAU;
use std::time::Duration;

use crate::audio::SoundEffect;
use crate::game::{GameEntity, GameState, GameStats};
use crate::player::{Player, PLAYER_SIZE, INVINCIBILITY_TIME};
use crate::xp::spawn_xp_gem;

const SPAWN_DISTANCE: f32 = 750.0;
const MAX_ENEMIES: usize = 300;

#[derive(Component)]
pub struct Enemy {
    pub health: f32,
    pub speed: f32,
    pub damage: f32,
    pub size: f32,
    pub xp: u32,
}

#[derive(Clone, Copy)]
enum EnemyKind {
    Zombie,
    Bat,
    Brute,
}

impl EnemyKind {
    fn color(&self) -> Color {
        match self {
            EnemyKind::Zombie => Color::srgb(0.85, 0.2, 0.2),
            EnemyKind::Bat => Color::srgb(0.6, 0.3, 0.9),
            EnemyKind::Brute => Color::srgb(0.3, 0.5, 0.15),
        }
    }

    fn stats(&self) -> Enemy {
        match self {
            EnemyKind::Zombie => Enemy {
                health: 10.0,
                speed: 90.0,
                damage: 10.0,
                size: 28.0,
                xp: 1,
            },
            // fast but weak
            EnemyKind::Bat => Enemy {
                health: 5.0,
                speed: 165.0,
                damage: 5.0,
                size: 20.0,
                xp: 2,
            },
            // slow tank
            EnemyKind::Brute => Enemy {
                health: 45.0,
                speed: 55.0,
                damage: 20.0,
                size: 46.0,
                xp: 5,
            },
        }
    }
}

#[derive(Resource)]
struct SpawnTimer(Timer);

pub struct EnemyPlugin;

impl Plugin for EnemyPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(SpawnTimer(Timer::from_seconds(1.0, TimerMode::Repeating)))
            .add_systems(
                Update,
                (
                    spawn_enemies,
                    move_enemies,
                    separate_enemies,
                    enemy_contact_damage,
                    enemy_death,
                )
                    .run_if(in_state(GameState::Playing)),
            );
    }
}

fn pick_enemy_kind(time_survived: f32, rng: &mut impl Rng) -> EnemyKind {
    let roll: f32 = rng.gen();
    if time_survived > 60.0 && roll < 0.15 {
        EnemyKind::Brute
    } else if time_survived > 30.0 && roll < 0.4 {
        EnemyKind::Bat
    } else {
        EnemyKind::Zombie
    }
}

fn spawn_enemies(
    mut commands: Commands,
    time: Res<Time>,
    mut timer: ResMut<SpawnTimer>,
    stats: Res<GameStats>,
    player_query: Query<&Transform, With<Player>>,
    enemies: Query<(), With<Enemy>>,
) {
    // the longer you survive the faster enemies spawn
    let interval = (1.0 - stats.time_survived / 120.0).max(0.3);
    timer.0.set_duration(Duration::from_secs_f32(interval));
    timer.0.tick(time.delta());
    if !timer.0.just_finished() {
        return;
    }
    if enemies.iter().count() >= MAX_ENEMIES {
        return;
    }
    let Ok(player_transform) = player_query.get_single() else {
        return;
    };

    let mut rng = rand::thread_rng();
    // every 30 seconds one more enemy per spawn
    let group_size = 1 + (stats.time_survived / 30.0) as u32;

    for _ in 0..group_size {
        // spawn on a circle around the player, outside of the screen
        let angle = rng.gen_range(0.0..TAU);
        let position = player_transform.translation.truncate()
            + Vec2::new(angle.cos(), angle.sin()) * SPAWN_DISTANCE;

        let kind = pick_enemy_kind(stats.time_survived, &mut rng);
        let mut enemy = kind.stats();
        // enemies also get more health over time
        enemy.health *= 1.0 + stats.time_survived / 60.0;

        commands.spawn((
            Sprite::from_color(kind.color(), Vec2::splat(enemy.size)),
            Transform::from_xyz(position.x, position.y, 5.0),
            enemy,
            GameEntity,
        ));
    }
}

fn move_enemies(
    time: Res<Time>,
    player_query: Query<&Transform, With<Player>>,
    mut enemies: Query<(&mut Transform, &Enemy), Without<Player>>,
) {
    let Ok(player_transform) = player_query.get_single() else {
        return;
    };
    let player_pos = player_transform.translation.truncate();

    for (mut transform, enemy) in enemies.iter_mut() {
        let direction = (player_pos - transform.translation.truncate()).normalize_or_zero();
        transform.translation += (direction * enemy.speed * time.delta_secs()).extend(0.0);
    }
}

/// Pushes enemies away from each other so they don't all stack into one square.
/// It checks every pair, which is slow-ish, but fine for a few hundred enemies.
fn separate_enemies(mut enemies: Query<(&mut Transform, &Enemy)>) {
    let positions: Vec<(Vec2, f32)> = enemies
        .iter()
        .map(|(transform, enemy)| (transform.translation.truncate(), enemy.size))
        .collect();

    for (i, (mut transform, enemy)) in enemies.iter_mut().enumerate() {
        let my_pos = transform.translation.truncate();
        let mut push = Vec2::ZERO;

        for (j, (other_pos, other_size)) in positions.iter().enumerate() {
            if i == j {
                continue;
            }
            let min_distance = (enemy.size + other_size) / 2.0;
            let difference = my_pos - *other_pos;
            let distance = difference.length();
            if distance < min_distance && distance > 0.01 {
                push += difference / distance * (min_distance - distance);
            }
        }

        transform.translation += (push * 0.5).extend(0.0);
    }
}

fn enemy_contact_damage(
    enemies: Query<(&Transform, &Enemy)>,
    mut player_query: Query<(&Transform, &mut Player)>,
    mut sounds: EventWriter<SoundEffect>,
) {
    let Ok((player_transform, mut player)) = player_query.get_single_mut() else {
        return;
    };
    // still blinking from the last hit
    if player.hurt_cooldown > 0.0 {
        return;
    }
    let player_pos = player_transform.translation.truncate();

    for (enemy_transform, enemy) in enemies.iter() {
        let distance = player_pos.distance(enemy_transform.translation.truncate());
        if distance < (PLAYER_SIZE + enemy.size) / 2.0 {
            player.health -= enemy.damage;
            player.hurt_cooldown = INVINCIBILITY_TIME;
            sounds.send(SoundEffect::Hurt);
            break;
        }
    }
}

fn enemy_death(
    mut commands: Commands,
    enemies: Query<(Entity, &Transform, &Enemy)>,
    mut stats: ResMut<GameStats>,
) {
    for (entity, transform, enemy) in enemies.iter() {
        if enemy.health <= 0.0 {
            commands.entity(entity).despawn();
            spawn_xp_gem(&mut commands, transform.translation.truncate(), enemy.xp);
            stats.kills += 1;
        }
    }
}
