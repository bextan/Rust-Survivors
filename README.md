# Rusty Survivors

Small game inspired by Vampire Survivors, made with Rust + [Bevy](https://bevyengine.org/) 0.15.
I made it to learn Bevy and how ECS works.

You walk around, your weapons shoot by themselves at the closest enemy.
Enemies come from every side and get stronger the longer you survive.
Killed enemies drop xp gems, and every level up you choose one of 3 random upgrades.

## Controls

| Key | Action |
| --- | --- |
| WASD / Arrow keys | move |
| 1 / 2 / 3 | choose upgrade on level up |
| Space | start game (menu) |
| Enter | back to menu (game over) |

## Features

- auto aiming projectiles (multishot upgrade fires a fan of bullets)
- holy aura weapon that damages enemies close to you
- 3 enemy types: zombie (normal), bat (fast, weak), brute (slow tank)
- difficulty goes up over time (faster spawns, bigger groups, more hp)
- xp gems with magnet pickup, level up screen with 7 different upgrades
- HUD with hp bar, xp bar, timer and kill counter
- chiptune background music and sound effects

## How to run

You need Rust installed (https://rustup.rs).

```
cargo run --release
```

The first build takes a while because Bevy is big. `cargo run` also works,
dependencies are optimized in debug mode too (see `Cargo.toml`).

## Project structure

```
src/
  main.rs       - creates the app and adds all the plugins
  game.rs       - game states (Menu, Playing, LevelUp, GameOver), run stats, cleanup
  player.rs     - player movement, health, death
  camera.rs     - camera following the player, endless ground decorations
  enemy.rs      - enemy types, spawning, movement, contact damage, death
  weapons.rs    - projectiles and the aura weapon
  xp.rs         - xp gems, pickup and leveling
  upgrades.rs   - level up screen and upgrade logic
  ui.rs         - main menu, HUD and game over screen
  audio.rs      - music and sound effects (other modules send a SoundEffect event)
assets/audio/   - music and sounds (generated)
tools/
  gen_audio.py  - python script that generates the music and sounds
```

Every file is a Bevy `Plugin`, so `main.rs` stays small.

## Music & sounds

All audio is generated with `tools/gen_audio.py` (square/triangle waves + noise),
so there are no downloaded assets. To make them again:

```
python tools/gen_audio.py
```

## Ideas for later

- more weapons (whip, orbiting books...)
- sprites instead of colored squares
- boss every few minutes
- save high score
