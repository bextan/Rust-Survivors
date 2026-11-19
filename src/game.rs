use bevy::prelude::*;

#[derive(States, Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GameState {
    #[default]
    Menu,
    Playing,
    GameOver,
}

/// Everything with this marker gets deleted when we go back to the menu
#[derive(Component)]
pub struct GameEntity;

/// Stats of the current run
#[derive(Resource, Default)]
pub struct GameStats {
    pub kills: u32,
}

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<GameState>()
            .init_resource::<GameStats>()
            .add_systems(OnEnter(GameState::Menu), cleanup_game);
    }
}

fn cleanup_game(
    mut commands: Commands,
    query: Query<Entity, With<GameEntity>>,
    mut stats: ResMut<GameStats>,
) {
    for entity in query.iter() {
        commands.entity(entity).despawn_recursive();
    }
    *stats = GameStats::default();
}
