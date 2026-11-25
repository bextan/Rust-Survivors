// Rusty Survivors - a small Vampire Survivors-like game made with Bevy.
// Every part of the game is its own plugin in its own file.

use bevy::prelude::*;

mod audio;
mod camera;
mod enemy;
mod game;
mod player;
mod ui;
mod upgrades;
mod weapons;
mod xp;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Rusty Survivors".to_string(),
                resolution: (1280.0, 720.0).into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::srgb(0.1, 0.13, 0.1)))
        .add_plugins((
            game::GamePlugin,
            camera::CameraPlugin,
            player::PlayerPlugin,
            enemy::EnemyPlugin,
            weapons::WeaponsPlugin,
            xp::XpPlugin,
            upgrades::UpgradesPlugin,
            ui::UiPlugin,
            audio::GameAudioPlugin,
        ))
        .run();
}
