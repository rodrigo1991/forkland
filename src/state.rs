//! Game flow: title, mission briefing, play, results. Plus the pause substate
//! and the marker for everything that belongs to one run.

use bevy::prelude::*;

use crate::AppSystems;
use crate::input::Controls;

pub fn plugin(app: &mut App) {
    app.init_state::<GamePhase>()
        .add_sub_state::<Pause>()
        .init_resource::<Session>()
        .add_systems(OnExit(GamePhase::GameOver), despawn_run_entities)
        .add_systems(OnExit(GamePhase::Victory), despawn_run_entities)
        .add_systems(Update, menu_input.in_set(AppSystems::Input));
}

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GamePhase {
    #[default]
    Title,
    Story,
    Playing,
    GameOver,
    Victory,
}

/// Pausing freezes the simulation. Only exists while a run is being played.
#[derive(SubStates, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[source(GamePhase = GamePhase::Playing)]
pub enum Pause {
    #[default]
    Running,
    Paused,
}

/// Marks everything that belongs to one run.
#[derive(Component, Default)]
pub struct RunScoped;

/// Who is deployed this run and which commando P1 picked.
#[derive(Resource)]
pub struct Session {
    pub players: usize,
    pub character: usize,
    /// Seconds left of the stage-name banner.
    pub intro: f32,
}

impl Default for Session {
    fn default() -> Self {
        Self {
            players: 1,
            character: 0,
            intro: 0.0,
        }
    }
}

fn menu_input(
    mut next: ResMut<NextState<GamePhase>>,
    phase: Res<State<GamePhase>>,
    mut session: ResMut<Session>,
    controls: Controls,
) {
    match phase.get() {
        GamePhase::Title => {
            if controls.menu_axis() != 0.0 {
                session.character = (session.character + 1) % 2;
            }
            if controls.p2_join() {
                session.players = 2;
                session.character = 0;
                next.set(GamePhase::Story);
            } else if controls.p1_confirm() {
                session.players = 1;
                next.set(GamePhase::Story);
            }
        }
        GamePhase::Story => {
            if controls.p1_confirm() || controls.p2_join() {
                next.set(GamePhase::Playing);
            }
        }
        GamePhase::Playing => {}
        GamePhase::GameOver | GamePhase::Victory => {
            if controls.p1_confirm() || controls.p2_join() || controls.restart() {
                next.set(GamePhase::Title);
            }
        }
    }
}

fn despawn_run_entities(mut commands: Commands, entities: Query<Entity, With<RunScoped>>) {
    for entity in &entities {
        commands.entity(entity).despawn();
    }
}
