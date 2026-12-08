//! FORKLAND: a Contra-style run-and-gun through the Falkland Islands.
//!
//! The Red Falks army has seized the islands. Andy and Rodrigo hit the beach
//! at dawn, fight through soldiers, dogs, drones and turrets, and bring down
//! the gunship holding the coast.
//!
//! Sprites and music are embedded from `assets/` at compile time; the sound
//! effects are synthesized in code.

mod art;
mod audio;
mod boss;
mod camera;
mod combat;
mod embedded_assets;
mod enemies;
mod fx;
mod hud;
mod input;
mod level;
mod physics;
mod player;
mod state;
mod weapons;

use bevy::prelude::*;
use bevy_sdl_gamepad::SdlGamepadPlugin;

use crate::state::{GamePhase, Pause};

fn main() -> AppExit {
    App::new().add_plugins(AppPlugin).run()
}

struct AppPlugin;

impl Plugin for AppPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "FORKLAND - Operation: Sea Lion Beach".to_string(),
                        resolution: (1280, 720).into(),
                        resizable: true,
                        ..default()
                    }),
                    ..default()
                })
                // Pixel art: sample textures without filtering.
                .set(ImagePlugin::default_nearest())
                // Controllers are read through SDL instead of gilrs.
                .disable::<GilrsPlugin>(),
            SdlGamepadPlugin::default(),
        ));
        embedded_assets::register(app);
        app.add_plugins(game);
    }
}

/// The game itself, independent of windowing and platform plugins.
fn game(app: &mut App) {
    app.configure_sets(
        Update,
        (
            AppSystems::Input,
            AppSystems::Simulation,
            AppSystems::Presentation,
        )
            .chain(),
    )
    .configure_sets(
        Update,
        AppSystems::Simulation
            .run_if(in_state(GamePhase::Playing))
            .run_if(not(in_state(Pause::Paused))),
    )
    .add_plugins((
        art::plugin,
        state::plugin,
        input::plugin,
        audio::plugin,
        level::plugin,
        camera::plugin,
        fx::plugin,
        player::plugin,
        enemies::plugin,
        boss::plugin,
        combat::plugin,
        hud::plugin,
    ));
}

/// Top-level order of the `Update` schedule.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum AppSystems {
    /// Menu, pause and restart input.
    Input,
    /// The game simulation, frozen while paused.
    Simulation,
    /// HUD, effects, sound playback and camera presentation.
    Presentation,
}
