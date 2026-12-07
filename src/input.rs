//! Player controls: keyboard bindings, controller assignment (first pad drives
//! P1, second pad drives P2), pause, and per-player controller rumble.

use std::time::Duration;

use bevy::ecs::system::SystemParam;
use bevy::input::gamepad::{GamepadButton, GamepadRumbleIntensity, GamepadRumbleRequest};
use bevy::prelude::*;
use bevy_sdl_gamepad::SdlGamepad;

use crate::AppSystems;
use crate::state::{GamePhase, Pause};

pub fn plugin(app: &mut App) {
    app.add_message::<Rumble>()
        .add_systems(Update, send_rumble.in_set(AppSystems::Presentation))
        .add_systems(
            Update,
            toggle_pause
                .in_set(AppSystems::Input)
                .run_if(in_state(GamePhase::Playing)),
        );
}

/// Stick or D-pad input below this length is ignored.
const PAD_DEAD_ZONE: f32 = 0.18;

/// Connected controllers, assigned to players in connection order.
#[derive(SystemParam)]
pub struct PlayerPads<'w, 's> {
    pads: Query<'w, 's, (Entity, &'static Gamepad, &'static SdlGamepad)>,
}

impl PlayerPads<'_, '_> {
    /// The controller entity that drives `player`, if one is connected.
    pub fn entity(&self, player: usize) -> Option<Entity> {
        let mut pads: Vec<(u32, Entity)> = self
            .pads
            .iter()
            .map(|(entity, _, sdl)| (sdl.instance_id(), entity))
            .collect();
        // SDL instance IDs increase monotonically in connection order, so the
        // first pad stays P1 and the second stays P2.
        pads.sort_by_key(|(instance_id, _)| *instance_id);
        pads.get(player).map(|&(_, entity)| entity)
    }

    /// The controller that drives `player`, if one is connected.
    pub fn get(&self, player: usize) -> Option<&Gamepad> {
        let entity = self.entity(player)?;
        self.pads.get(entity).ok().map(|(_, pad, _)| pad)
    }
}

/// Every input binding: P1 uses WASD + J (fire) + Space (jump), P2 the arrows
/// + . / /, and each player can also use their own controller.
#[derive(SystemParam)]
pub struct Controls<'w, 's> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    pads: PlayerPads<'w, 's>,
}

impl Controls<'_, '_> {
    /// Requested movement for `player`, at most unit length.
    pub fn movement(&self, player: usize) -> Vec2 {
        let (left, right, up, down) = if player == 0 {
            (KeyCode::KeyA, KeyCode::KeyD, KeyCode::KeyW, KeyCode::KeyS)
        } else {
            (
                KeyCode::ArrowLeft,
                KeyCode::ArrowRight,
                KeyCode::ArrowUp,
                KeyCode::ArrowDown,
            )
        };
        let mut direction = Vec2::ZERO;
        if self.keys.pressed(left) {
            direction.x -= 1.0;
        }
        if self.keys.pressed(right) {
            direction.x += 1.0;
        }
        if self.keys.pressed(up) {
            direction.y += 1.0;
        }
        if self.keys.pressed(down) {
            direction.y -= 1.0;
        }
        if let Some(pad) = self.pads.get(player) {
            let stick = pad.left_stick() + pad.dpad();
            if stick.length_squared() > PAD_DEAD_ZONE * PAD_DEAD_ZONE {
                direction += stick;
            }
        }
        if direction.length() > 1.0 {
            direction = direction.normalize();
        }
        direction
    }

    /// Whether `player` is holding a fire button.
    pub fn fire(&self, player: usize) -> bool {
        let keyboard = if player == 0 {
            self.keys.pressed(KeyCode::KeyJ)
        } else {
            self.keys.pressed(KeyCode::Period) || self.keys.pressed(KeyCode::ShiftRight)
        };
        keyboard
            || self.pads.get(player).is_some_and(|pad| {
                pad.pressed(GamepadButton::South)
                    || pad.pressed(GamepadButton::West)
                    || pad.pressed(GamepadButton::RightTrigger)
            })
    }

    /// Whether `player` just pressed jump.
    pub fn jump(&self, player: usize) -> bool {
        let keyboard = if player == 0 {
            self.keys.just_pressed(KeyCode::Space)
        } else {
            self.keys.just_pressed(KeyCode::Slash)
        };
        keyboard
            || self
                .pads
                .get(player)
                .is_some_and(|pad| pad.just_pressed(GamepadButton::East))
    }

    /// START on either pad, or P, pauses and resumes.
    pub fn pause(&self) -> bool {
        let pad_pause = |player| {
            self.pads
                .get(player)
                .is_some_and(|pad| pad.just_pressed(GamepadButton::Start))
        };
        pad_pause(0) || pad_pause(1) || self.keys.just_pressed(KeyCode::KeyP)
    }

    /// P1 confirms menus with Space, J, or the first pad's START / South.
    pub fn p1_confirm(&self) -> bool {
        self.keys.just_pressed(KeyCode::Space)
            || self.keys.just_pressed(KeyCode::KeyJ)
            || self.pad_confirm(0)
    }

    /// P2 joins with ENTER or the second pad's START / South.
    pub fn p2_join(&self) -> bool {
        self.keys.just_pressed(KeyCode::Enter)
            || self.keys.just_pressed(KeyCode::NumpadEnter)
            || self.pad_confirm(1)
    }

    /// R plays again from a results screen.
    pub fn restart(&self) -> bool {
        self.keys.just_pressed(KeyCode::KeyR)
    }

    /// Menu character-select left/right: -1, 0 or 1 on the frame it changes.
    pub fn menu_axis(&self) -> f32 {
        let mut axis = 0.0;
        if self.keys.just_pressed(KeyCode::KeyA) || self.keys.just_pressed(KeyCode::ArrowLeft) {
            axis -= 1.0;
        }
        if self.keys.just_pressed(KeyCode::KeyD) || self.keys.just_pressed(KeyCode::ArrowRight) {
            axis += 1.0;
        }
        if let Some(pad) = self.pads.get(0) {
            if pad.just_pressed(GamepadButton::DPadLeft) {
                axis -= 1.0;
            }
            if pad.just_pressed(GamepadButton::DPadRight) {
                axis += 1.0;
            }
        }
        axis
    }

    fn pad_confirm(&self, player: usize) -> bool {
        self.pads.get(player).is_some_and(|pad| {
            pad.just_pressed(GamepadButton::Start) || pad.just_pressed(GamepadButton::South)
        })
    }
}

/// Request a short rumble on one player's controller. Players on the keyboard
/// simply get none.
#[derive(Message, Debug, Clone, Copy)]
pub struct Rumble {
    pub player: usize,
    pub strong: f32,
    pub weak: f32,
    pub duration: Duration,
}

impl Rumble {
    pub fn new(player: usize, strong: f32, weak: f32, millis: u64) -> Self {
        Self {
            player,
            strong,
            weak,
            duration: Duration::from_millis(millis),
        }
    }
}

fn send_rumble(
    mut requests: MessageReader<Rumble>,
    pads: PlayerPads,
    mut rumble: MessageWriter<GamepadRumbleRequest>,
) {
    for request in requests.read() {
        let Some(gamepad) = pads.entity(request.player) else {
            continue;
        };
        rumble.write(GamepadRumbleRequest::Add {
            gamepad,
            intensity: GamepadRumbleIntensity {
                strong_motor: request.strong,
                weak_motor: request.weak,
            },
            duration: request.duration,
        });
    }
}

fn toggle_pause(controls: Controls, pause: Res<State<Pause>>, mut next: ResMut<NextState<Pause>>) {
    if controls.pause() {
        next.set(match pause.get() {
            Pause::Running => Pause::Paused,
            Pause::Paused => Pause::Running,
        });
    }
}
