use bevy::prelude::*;
use rand::Rng;

use crate::player::Player;

const CAMERA_SMOOTHNESS: f32 = 5.0;
const DECORATION_COUNT: usize = 350;
// decorations live in a square of this size around the camera
const DECORATION_AREA: f32 = 2400.0;

/// Small squares on the ground, so you can actually see that you are moving
#[derive(Component)]
struct Decoration;

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (spawn_camera, spawn_decorations))
            .add_systems(Update, (camera_follow_player, wrap_decorations));
    }
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn spawn_decorations(mut commands: Commands) {
    let mut rng = rand::thread_rng();
    let half = DECORATION_AREA / 2.0;

    for _ in 0..DECORATION_COUNT {
        let x = rng.gen_range(-half..half);
        let y = rng.gen_range(-half..half);
        let size = rng.gen_range(4.0..14.0);
        let shade = rng.gen_range(0.14..0.22);

        commands.spawn((
            Sprite::from_color(Color::srgb(shade, shade + 0.06, shade), Vec2::splat(size)),
            Transform::from_xyz(x, y, 0.0),
            Decoration,
        ));
    }
}

fn camera_follow_player(
    time: Res<Time>,
    player_query: Query<&Transform, (With<Player>, Without<Camera2d>)>,
    mut camera_query: Query<&mut Transform, With<Camera2d>>,
) {
    let Ok(player_transform) = player_query.get_single() else {
        return;
    };
    let Ok(mut camera_transform) = camera_query.get_single_mut() else {
        return;
    };

    // lerp a bit every frame so the camera movement is smooth
    let target = player_transform.translation.truncate();
    let current = camera_transform.translation.truncate();
    let t = (CAMERA_SMOOTHNESS * time.delta_secs()).min(1.0);
    let new_position = current.lerp(target, t);

    camera_transform.translation.x = new_position.x;
    camera_transform.translation.y = new_position.y;
}

/// When a decoration gets too far from the camera, move it to the other side.
/// This way the ground looks endless with only a few hundred sprites.
fn wrap_decorations(
    camera_query: Query<&Transform, (With<Camera2d>, Without<Decoration>)>,
    mut decorations: Query<&mut Transform, With<Decoration>>,
) {
    let Ok(camera_transform) = camera_query.get_single() else {
        return;
    };
    let camera_pos = camera_transform.translation;
    let half = DECORATION_AREA / 2.0;

    for mut transform in decorations.iter_mut() {
        if transform.translation.x < camera_pos.x - half {
            transform.translation.x += DECORATION_AREA;
        } else if transform.translation.x > camera_pos.x + half {
            transform.translation.x -= DECORATION_AREA;
        }
        if transform.translation.y < camera_pos.y - half {
            transform.translation.y += DECORATION_AREA;
        } else if transform.translation.y > camera_pos.y + half {
            transform.translation.y -= DECORATION_AREA;
        }
    }
}
