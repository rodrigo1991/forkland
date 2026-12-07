# AGENTS.md

## Scope
- Single Rust/Bevy crate at the repo root; all code is in `src/`, no workspace, no external asset files.
- `README.md` documents the game and controls; this file covers how to work on it.

## Verify
- Work from `/Users/b528sj/Downloads/forkland`; all paths here are relative to it.
- `cargo build` is the only check. There are no tests, CI, lint, clippy, formatter config, or codegen. `cargo fmt` is safe.
- `cargo run` for a smoke test. Debug startup takes several seconds (all audio is synthesized at boot, shaders compile) before the window accepts input.
- Benign: the linker warns `__eh_frame section too large`.
- If a runtime ECS panic reports `B0001`, rebuild with `cargo build --features bevy/debug` to get real system/query names.

## Architecture
- Entrypoint: `src/main.rs` wires the plugins and orders `AppSystems::{Input, Simulation, Presentation}` with `.chain()`.
- `Simulation` is gated on `GamePhase::Playing` and `not(Pause::Paused)`. Put gameplay there; HUD, audio playback, camera presentation go in `Presentation`.
- Flow: `Title → Story → Playing → GameOver/Victory` with a `Pause` substate. `RunScoped` marks per-run entities; they are despawned on exiting `GameOver`/`Victory`, and stage, players and HUD are respawned by `OnEnter(Playing)` systems.
- Playfield is 640×360 (window 1280×720), camera fixed at y=100; the stage is 7680 wide and the boss triggers at `camera.right() >= 7020`. The camera only ever scrolls right.
- Level data lives in `terrain()`, `SPAWNS` and `PODS` in `src/level.rs`; an enemy's `y` is the surface top (drones use it as hover height).
- `src/physics.rs` is AABB movement; `BlockKind::Platform` is a one-way platform. Use `ground_at` for surface queries.

## Bevy 0.20 quirks
- `Anchor` is a component (`Anchor::CENTER_LEFT`), not a `Sprite` field.
- 2D text uses `Text2d` + `TextFont` + `TextColor`; `DespawnOnExit` is in the prelude.
- Camera uses `ScalingMode::Fixed { width: 640, height: 360 }`; keep `fit_viewport` letterboxing intact when touching window/camera code.
- Avoid `B0001`: add `Without<...>` filters when two queries in the same system mutably access `Transform`/`Sprite`/`Visibility` (turrets vs barrels, boss vs rotor, player vs gun).
- `Query<&mut T>` needs `.iter_mut()` (or `&mut query`); `.iter()` does not compile.

## Input and game feel
- P1: WASD, `J` fire, `Space` jump. Space is jump-only — do not add it back to fire.
- P2: arrows, `.`/right Shift fire, `/` jump. Pads go through `bevy_sdl_gamepad` (Gilrs disabled): South/West/right trigger fire, East jump, Start pause/confirm.
- Menus: A/D changes commando; Space/J/pad confirms; Enter or pad 2 joins as P2.
- Gamepad and rumble paths are compile-only here; no controller hardware is available.

## Gotchas
- `SpriteAssets` and `Sounds` implement `FromWorld`, so they are built when their plugin is added — `DefaultPlugins` must stay ahead of the game plugins.
- All art, backdrops and audio are generated in `art.rs`/`audio.rs` at startup; don't introduce external asset files without a strong reason.
- HUD entities use `HudOffset` and are repositioned camera-relative every frame; don't give them world-space coordinates.
- The repo has no commits yet; don't rely on `git log`/history for intent.
