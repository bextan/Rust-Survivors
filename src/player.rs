use bevy::prelude::*;

use crate::game::{GameEntity, GameState};

pub const PLAYER_SIZE: f32 = 32.0;
pub const INVINCIBILITY_TIME: f32 = 0.5;
const PLAYER_COLOR: Color = Color::srgb(0.3, 0.6, 1.0);
const HURT_COLOR: Color = Color::srgb(1.0, 0.35, 0.35);

#[derive(Component)]
pub struct Player {
    pub speed: f32,
    pub health: f32,
    pub max_health: f32,
    pub pickup_radius: f32,
    /// seconds left where the player can't take damage again
    pub hurt_cooldown: f32,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            speed: 220.0,
            health: 100.0,
            max_health: 100.0,
            pickup_radius: 100.0,
            hurt_cooldown: 0.0,
        }
    }
}

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnExit(GameState::Menu), spawn_player)
            .add_systems(
                Update,
                (move_player, update_hurt_cooldown, check_player_death)
                    .run_if(in_state(GameState::Playing)),
            );
    }
}

fn spawn_player(mut commands: Commands) {
    commands.spawn((
        Sprite::from_color(PLAYER_COLOR, Vec2::splat(PLAYER_SIZE)),
        Transform::from_xyz(0.0, 0.0, 10.0),
        Player::default(),
        GameEntity,
    ));
}

fn move_player(
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut query: Query<(&mut Transform, &Player)>,
) {
    let Ok((mut transform, player)) = query.get_single_mut() else {
        return;
    };

    let mut direction = Vec2::ZERO;
    if keyboard.pressed(KeyCode::KeyW) || keyboard.pressed(KeyCode::ArrowUp) {
        direction.y += 1.0;
    }
    if keyboard.pressed(KeyCode::KeyS) || keyboard.pressed(KeyCode::ArrowDown) {
        direction.y -= 1.0;
    }
    if keyboard.pressed(KeyCode::KeyA) || keyboard.pressed(KeyCode::ArrowLeft) {
        direction.x -= 1.0;
    }
    if keyboard.pressed(KeyCode::KeyD) || keyboard.pressed(KeyCode::ArrowRight) {
        direction.x += 1.0;
    }

    // normalize so diagonal movement isn't faster
    if direction != Vec2::ZERO {
        let movement = direction.normalize() * player.speed * time.delta_secs();
        transform.translation += movement.extend(0.0);
    }
}

fn update_hurt_cooldown(time: Res<Time>, mut query: Query<(&mut Player, &mut Sprite)>) {
    for (mut player, mut sprite) in query.iter_mut() {
        player.hurt_cooldown -= time.delta_secs();
        // player is red while invincible
        sprite.color = if player.hurt_cooldown > 0.0 {
            HURT_COLOR
        } else {
            PLAYER_COLOR
        };
    }
}

fn check_player_death(query: Query<&Player>, mut next_state: ResMut<NextState<GameState>>) {
    if let Ok(player) = query.get_single() {
        if player.health <= 0.0 {
            next_state.set(GameState::GameOver);
        }
    }
}
