use bevy::audio::Volume;
use bevy::prelude::*;

/// Other modules send this event when something should make a sound
#[derive(Event, Clone, Copy, PartialEq)]
pub enum SoundEffect {
    Shoot,
    Hit,
    Pickup,
    LevelUp,
    Hurt,
}

#[derive(Resource)]
struct SoundAssets {
    shoot: Handle<AudioSource>,
    hit: Handle<AudioSource>,
    pickup: Handle<AudioSource>,
    level_up: Handle<AudioSource>,
    hurt: Handle<AudioSource>,
}

pub struct GameAudioPlugin;

impl Plugin for GameAudioPlugin {
    fn build(&self, app: &mut App) {
        app.add_event::<SoundEffect>()
            .add_systems(Startup, (load_sounds, start_music))
            .add_systems(Update, play_sound_effects);
    }
}

fn load_sounds(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(SoundAssets {
        shoot: asset_server.load("audio/shoot.wav"),
        hit: asset_server.load("audio/hit.wav"),
        pickup: asset_server.load("audio/pickup.wav"),
        level_up: asset_server.load("audio/level_up.wav"),
        hurt: asset_server.load("audio/hurt.wav"),
    });
}

fn start_music(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((
        AudioPlayer::new(asset_server.load("audio/music.wav")),
        PlaybackSettings::LOOP.with_volume(Volume::new(0.35)),
    ));
}

fn play_sound_effects(
    mut commands: Commands,
    mut events: EventReader<SoundEffect>,
    sounds: Res<SoundAssets>,
) {
    // play every kind of sound only once per frame, otherwise 20 hits at once are super loud
    let mut already_played: Vec<SoundEffect> = Vec::new();

    for sound in events.read() {
        if already_played.contains(sound) {
            continue;
        }
        already_played.push(*sound);

        let (handle, volume) = match sound {
            SoundEffect::Shoot => (sounds.shoot.clone(), 0.15),
            SoundEffect::Hit => (sounds.hit.clone(), 0.25),
            SoundEffect::Pickup => (sounds.pickup.clone(), 0.2),
            SoundEffect::LevelUp => (sounds.level_up.clone(), 0.5),
            SoundEffect::Hurt => (sounds.hurt.clone(), 0.4),
        };

        commands.spawn((
            AudioPlayer::new(handle),
            PlaybackSettings::DESPAWN.with_volume(Volume::new(volume)),
        ));
    }
}
