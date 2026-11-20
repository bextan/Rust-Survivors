use bevy::prelude::*;
use rand::Rng;
use std::f32::consts::TAU;

use crate::game::{GameEntity, GameState, GameStats};
use crate::player::{Player, INVINCIBILITY_TIME, PLAYER_SIZE};
use crate::xp::spawn_xp_gem;

const SPAWN_DISTANCE: f32 = 750.0;
const ENEMY_SIZE: f32 = 28.0;
const ENEMY_COLOR: Color = Color::srgb(0.85, 0.2, 0.2);

#[derive(Component)]
pub struct Enemy {
    pub health: f32,
    pub speed: f32,
    pub damage: f32,
    pub size: f32,
    pub xp: u32,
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
                    enemy_contact_damage,
                    enemy_death,
                )
                    .run_if(in_state(GameState::Playing)),
            );
    }
}

fn spawn_enemies(
    mut commands: Commands,
    time: Res<Time>,
    mut timer: ResMut<SpawnTimer>,
    player_query: Query<&Transform, With<Player>>,
) {
    timer.0.tick(time.delta());
    if !timer.0.just_finished() {
        return;
    }
    let Ok(player_transform) = player_query.get_single() else {
        return;
    };

    // spawn on a circle around the player, outside of the screen
    let mut rng = rand::thread_rng();
    let angle = rng.gen_range(0.0..TAU);
    let position =
        player_transform.translation.truncate() + Vec2::new(angle.cos(), angle.sin()) * SPAWN_DISTANCE;

    commands.spawn((
        Sprite::from_color(ENEMY_COLOR, Vec2::splat(ENEMY_SIZE)),
        Transform::from_xyz(position.x, position.y, 5.0),
        Enemy {
            health: 10.0,
            speed: 90.0,
            damage: 10.0,
            size: ENEMY_SIZE,
            xp: 1,
        },
        GameEntity,
    ));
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

fn enemy_contact_damage(
    enemies: Query<(&Transform, &Enemy)>,
    mut player_query: Query<(&Transform, &mut Player)>,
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
