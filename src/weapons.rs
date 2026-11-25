use bevy::prelude::*;

use crate::audio::SoundEffect;
use crate::enemy::Enemy;
use crate::game::{GameEntity, GameState};
use crate::player::Player;

const PROJECTILE_SIZE: f32 = 10.0;
const PROJECTILE_COLOR: Color = Color::srgb(1.0, 0.9, 0.3);
const PROJECTILE_LIFETIME: f32 = 1.5;
const SHOOT_RANGE: f32 = 600.0;
const MULTISHOT_SPREAD: f32 = 0.2; // radians between projectiles

const AURA_BASE_RADIUS: f32 = 70.0;
const AURA_TICK: f32 = 0.5;

/// Stats of the player's weapons, upgrades change these
#[derive(Resource)]
pub struct WeaponStats {
    pub damage: f32,
    pub fire_cooldown: f32,
    pub projectile_count: u32,
    pub projectile_speed: f32,
    pub aura_level: u32,
}

impl Default for WeaponStats {
    fn default() -> Self {
        Self {
            damage: 5.0,
            fire_cooldown: 0.8,
            projectile_count: 1,
            projectile_speed: 500.0,
            aura_level: 0,
        }
    }
}

impl WeaponStats {
    pub fn aura_radius(&self) -> f32 {
        AURA_BASE_RADIUS + 20.0 * self.aura_level as f32
    }

    pub fn aura_damage(&self) -> f32 {
        2.0 + 2.0 * self.aura_level as f32
    }
}

#[derive(Component)]
pub struct Projectile {
    velocity: Vec2,
    damage: f32,
    lifetime: f32,
}

/// Circle around the player that hurts enemies inside it (unlocked with an upgrade)
#[derive(Component)]
pub struct Aura;

/// Seconds until we can shoot again
#[derive(Resource)]
struct ShootTimer(f32);

#[derive(Resource)]
struct AuraTimer(Timer);

pub struct WeaponsPlugin;

impl Plugin for WeaponsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WeaponStats>()
            .insert_resource(ShootTimer(0.0))
            .insert_resource(AuraTimer(Timer::from_seconds(AURA_TICK, TimerMode::Repeating)))
            .add_systems(OnExit(GameState::Menu), (reset_weapons, spawn_aura))
            .add_systems(
                Update,
                (
                    (auto_shoot, move_projectiles, projectile_hits).chain(),
                    (aura_follow_player, aura_damage),
                )
                    .run_if(in_state(GameState::Playing)),
            );
    }
}

fn reset_weapons(mut stats: ResMut<WeaponStats>, mut shoot_timer: ResMut<ShootTimer>) {
    *stats = WeaponStats::default();
    shoot_timer.0 = 0.0;
}

fn auto_shoot(
    mut commands: Commands,
    time: Res<Time>,
    stats: Res<WeaponStats>,
    mut timer: ResMut<ShootTimer>,
    player_query: Query<&Transform, With<Player>>,
    enemies: Query<&Transform, With<Enemy>>,
    mut sounds: EventWriter<SoundEffect>,
) {
    timer.0 -= time.delta_secs();
    if timer.0 > 0.0 {
        return;
    }
    let Ok(player_transform) = player_query.get_single() else {
        return;
    };
    let player_pos = player_transform.translation.truncate();

    // find the closest enemy in range
    let mut target: Option<Vec2> = None;
    let mut closest_distance = SHOOT_RANGE;
    for enemy_transform in enemies.iter() {
        let enemy_pos = enemy_transform.translation.truncate();
        let distance = player_pos.distance(enemy_pos);
        if distance < closest_distance {
            closest_distance = distance;
            target = Some(enemy_pos);
        }
    }
    let Some(target) = target else {
        return;
    };

    timer.0 = stats.fire_cooldown;
    let direction = (target - player_pos).normalize_or_zero();
    let base_angle = direction.y.atan2(direction.x);

    // with more than one projectile they go out in a small fan
    let count = stats.projectile_count;
    for i in 0..count {
        let offset = (i as f32 - (count - 1) as f32 / 2.0) * MULTISHOT_SPREAD;
        let angle = base_angle + offset;
        let velocity = Vec2::new(angle.cos(), angle.sin()) * stats.projectile_speed;

        commands.spawn((
            Sprite::from_color(PROJECTILE_COLOR, Vec2::splat(PROJECTILE_SIZE)),
            Transform::from_xyz(player_pos.x, player_pos.y, 8.0),
            Projectile {
                velocity,
                damage: stats.damage,
                lifetime: PROJECTILE_LIFETIME,
            },
            GameEntity,
        ));
    }
    sounds.send(SoundEffect::Shoot);
}

fn move_projectiles(
    mut commands: Commands,
    time: Res<Time>,
    mut projectiles: Query<(Entity, &mut Transform, &mut Projectile)>,
) {
    for (entity, mut transform, mut projectile) in projectiles.iter_mut() {
        transform.translation += (projectile.velocity * time.delta_secs()).extend(0.0);
        projectile.lifetime -= time.delta_secs();
        if projectile.lifetime <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

fn projectile_hits(
    mut commands: Commands,
    projectiles: Query<(Entity, &Transform, &Projectile)>,
    mut enemies: Query<(&Transform, &mut Enemy)>,
    mut sounds: EventWriter<SoundEffect>,
) {
    for (projectile_entity, projectile_transform, projectile) in projectiles.iter() {
        // already despawned in move_projectiles
        if projectile.lifetime <= 0.0 {
            continue;
        }
        let projectile_pos = projectile_transform.translation.truncate();

        for (enemy_transform, mut enemy) in enemies.iter_mut() {
            if enemy.health <= 0.0 {
                continue; // dead, will be removed this frame
            }
            let distance = projectile_pos.distance(enemy_transform.translation.truncate());
            if distance < (enemy.size + PROJECTILE_SIZE) / 2.0 {
                enemy.health -= projectile.damage;
                commands.entity(projectile_entity).despawn();
                sounds.send(SoundEffect::Hit);
                break;
            }
        }
    }
}

fn spawn_aura(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    // hidden until the player picks the aura upgrade
    commands.spawn((
        Mesh2d(meshes.add(Circle::new(AURA_BASE_RADIUS))),
        MeshMaterial2d(materials.add(Color::srgba(0.6, 0.9, 1.0, 0.18))),
        Transform::from_xyz(0.0, 0.0, 1.0),
        Visibility::Hidden,
        Aura,
        GameEntity,
    ));
}

fn aura_follow_player(
    stats: Res<WeaponStats>,
    player_query: Query<&Transform, (With<Player>, Without<Aura>)>,
    mut aura_query: Query<(&mut Transform, &mut Visibility), With<Aura>>,
) {
    let Ok(player_transform) = player_query.get_single() else {
        return;
    };
    let Ok((mut transform, mut visibility)) = aura_query.get_single_mut() else {
        return;
    };

    transform.translation.x = player_transform.translation.x;
    transform.translation.y = player_transform.translation.y;

    // the mesh is made with the base radius, so scale it up for higher levels
    let scale = stats.aura_radius() / AURA_BASE_RADIUS;
    transform.scale = Vec3::new(scale, scale, 1.0);

    *visibility = if stats.aura_level > 0 {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
}

fn aura_damage(
    time: Res<Time>,
    stats: Res<WeaponStats>,
    mut timer: ResMut<AuraTimer>,
    player_query: Query<&Transform, With<Player>>,
    mut enemies: Query<(&Transform, &mut Enemy)>,
) {
    if stats.aura_level == 0 {
        return;
    }
    timer.0.tick(time.delta());
    if !timer.0.just_finished() {
        return;
    }
    let Ok(player_transform) = player_query.get_single() else {
        return;
    };
    let player_pos = player_transform.translation.truncate();

    for (enemy_transform, mut enemy) in enemies.iter_mut() {
        let distance = player_pos.distance(enemy_transform.translation.truncate());
        if distance < stats.aura_radius() + enemy.size / 2.0 {
            enemy.health -= stats.aura_damage();
        }
    }
}
