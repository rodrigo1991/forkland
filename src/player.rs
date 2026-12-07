//! The two commandos: platforming, eight-way aiming, weapons, death and
//! respawns.

use bevy::prelude::*;

use crate::AppSystems;
use crate::art::{SpriteAssets, commando, frame, set_frame};
use crate::audio::SoundEffect;
use crate::camera::GameCamera;
use crate::fx;
use crate::input::{Controls, Rumble};
use crate::level::{self, KILL_Y, Terrain};
use crate::physics;
use crate::state::{GamePhase, RunScoped, Session};
use crate::weapons::{self, Shot, Weapon};

const HALF: Vec2 = Vec2::new(12.0, 20.0);
const SPEED: f32 = 168.0;
const JUMP: f32 = 480.0;
const GRAVITY: f32 = 1050.0;
const MAX_FALL: f32 = 900.0;
const START_LIVES: u32 = 3;
/// How long a fallen commando stays on screen before vanishing.
const DEATH_SHOWN: f32 = 1.3;

#[derive(Component)]
pub struct Player {
    pub index: usize,
    pub character: usize,
    pub lives: u32,
    pub weapon: Weapon,
    pub cooldown: f32,
    pub invuln: f32,
    pub respawn: f32,
    pub dead: bool,
    pub facing: f32,
    pub aim: Vec2,
    pub vel: Vec2,
    pub grounded: bool,
    pub coyote: f32,
    pub jump_buffer: f32,
    pub anim: f32,
    /// Jumped rather than walked off a ledge, so airborne frames somersault.
    pub spin: bool,
    /// Seconds since the last death; drives the death animation.
    pub death: f32,
}

impl Player {
    fn new(index: usize, character: usize) -> Self {
        Self {
            index,
            character,
            lives: START_LIVES,
            weapon: Weapon::Rifle,
            cooldown: 0.0,
            invuln: 2.0,
            respawn: 0.0,
            dead: false,
            facing: 1.0,
            aim: Vec2::X,
            vel: Vec2::ZERO,
            grounded: false,
            coyote: 0.0,
            jump_buffer: 0.0,
            anim: 0.0,
            spin: false,
            death: 0.0,
        }
    }
}

/// The five pre-rendered rifle aims on the commando sheets.
#[derive(Clone, Copy, PartialEq, Eq)]
enum AimPose {
    Forward,
    DiagonalUp,
    Up,
    DiagonalDown,
    Down,
}

impl AimPose {
    fn of(aim: Vec2) -> Self {
        if aim.x.abs() < 0.1 {
            if aim.y > 0.0 { Self::Up } else { Self::Down }
        } else if aim.y > 0.1 {
            Self::DiagonalUp
        } else if aim.y < -0.1 {
            Self::DiagonalDown
        } else {
            Self::Forward
        }
    }

    /// Where the rifle's muzzle is drawn, relative to the body centre when
    /// facing right (mirrors `MUZZLE` in `tools/artgen/humans.py`).
    fn muzzle(self) -> Vec2 {
        match self {
            Self::Forward => Vec2::new(22.0, 9.0),
            Self::DiagonalUp => Vec2::new(17.0, 21.0),
            Self::Up => Vec2::new(6.0, 27.0),
            Self::DiagonalDown => Vec2::new(17.0, -3.0),
            Self::Down => Vec2::new(4.0, -12.0),
        }
    }
}

/// Something hurt a player; handled next by the death system.
#[derive(Message)]
pub struct PlayerHit {
    pub entity: Entity,
    /// Falls through invincibility (pits).
    pub force: bool,
}

#[derive(Resource, Default)]
struct RunOver {
    timer: f32,
}

pub fn plugin(app: &mut App) {
    app.add_message::<PlayerHit>()
        .init_resource::<RunOver>()
        .add_systems(OnEnter(GamePhase::Playing), spawn_players)
        .add_systems(
            Update,
            (player_control, player_hits, player_timers, game_over_check)
                .chain()
                .in_set(AppSystems::Simulation),
        );
}

fn spawn_players(mut commands: Commands, sprites: Res<SpriteAssets>, session: Res<Session>) {
    commands.insert_resource(RunOver::default());
    let characters = if session.players >= 2 {
        [0, 1]
    } else {
        [session.character, session.character]
    };
    let starts = [110.0, 170.0];
    for index in 0..session.players.min(2) {
        spawn_player(
            &mut commands,
            &sprites,
            index,
            characters[index],
            Vec2::new(starts[index], 24.0),
        );
    }
}

fn spawn_player(
    commands: &mut Commands,
    sprites: &SpriteAssets,
    index: usize,
    character: usize,
    position: Vec2,
) {
    commands.spawn((
        RunScoped,
        Player::new(index, character),
        sprites.players[character].sprite(frame(commando::IDLE, 0)),
        Transform::from_xyz(position.x, position.y, 2.0),
    ));
}

#[allow(clippy::too_many_arguments)]
fn player_control(
    mut commands: Commands,
    time: Res<Time>,
    controls: Controls,
    terrain: Res<Terrain>,
    camera: Res<GameCamera>,
    sprites: Res<SpriteAssets>,
    mut sounds: MessageWriter<SoundEffect>,
    mut hits: MessageWriter<PlayerHit>,
    shots: Query<&Shot>,
    mut players: Query<(
        Entity,
        &mut Player,
        &mut Transform,
        &mut Sprite,
        &mut Visibility,
    )>,
) {
    let dt = time.delta_secs().min(0.05);
    for (entity, mut player, mut transform, mut sprite, mut visibility) in &mut players {
        if player.dead {
            continue;
        }
        let input = controls.movement(player.index);
        let mut pos = transform.translation.truncate();
        let mut vel = player.vel;

        let vx = if input.x.abs() > 0.25 {
            input.x.signum() * SPEED
        } else {
            0.0
        };
        vel.x = vx;
        vel.y = (vel.y - GRAVITY * dt).max(-MAX_FALL);

        if controls.jump(player.index) {
            player.jump_buffer = 0.12;
        }
        player.jump_buffer = (player.jump_buffer - dt).max(0.0);
        if player.jump_buffer > 0.0 && (player.grounded || player.coyote > 0.0) {
            vel.y = JUMP;
            player.grounded = false;
            player.coyote = 0.0;
            player.jump_buffer = 0.0;
            player.spin = true;
            player.anim = 0.0;
            sounds.write(SoundEffect::Jump);
        }

        let grounded = physics::move_body(&mut pos, &mut vel, HALF, &terrain.0, dt);
        player.grounded = grounded;
        if grounded {
            player.coyote = 0.1;
            player.spin = false;
        } else {
            player.coyote = (player.coyote - dt).max(0.0);
        }
        player.vel = vel;

        // Never walk out of the camera.
        pos.x = pos
            .x
            .clamp(camera.left() + HALF.x + 4.0, camera.right() - HALF.x - 4.0);

        if pos.y < KILL_Y {
            hits.write(PlayerHit {
                entity,
                force: true,
            });
            continue;
        }

        transform.translation.x = pos.x;
        transform.translation.y = pos.y;

        // Eight-way aim; down/diagonal-down only work mid-air.
        let mut aim = Vec2::ZERO;
        if input.y > 0.3 {
            aim.y += 1.0;
        }
        if input.y < -0.3 && !grounded {
            aim.y -= 1.0;
        }
        if input.x > 0.3 {
            aim.x += 1.0;
        } else if input.x < -0.3 {
            aim.x -= 1.0;
        }
        if aim == Vec2::ZERO {
            aim = Vec2::new(player.facing, 0.0);
        } else {
            aim = aim.normalize();
        }
        if aim.x.abs() > 0.1 {
            player.facing = aim.x.signum();
        }
        player.aim = aim;

        let pose = AimPose::of(aim);
        let spinning = !grounded && player.spin;
        let index = if spinning {
            player.anim += dt * 16.0;
            frame(commando::SPIN, player.anim as usize)
        } else if !grounded {
            // Dropping off a ledge: hold a stride, rifle on target.
            player.anim += dt * 10.0;
            match pose {
                AimPose::Forward => frame(commando::RUN, 1),
                AimPose::DiagonalUp => frame(commando::RUN_UP, 1),
                AimPose::Up => frame(commando::IDLE_UP, 0),
                AimPose::DiagonalDown => frame(commando::RUN_DOWN, 1),
                AimPose::Down => frame(commando::FALL_DOWN, player.anim as usize),
            }
        } else if vx.abs() > 1.0 {
            player.anim += dt * 14.0;
            let row = match pose {
                AimPose::Forward => commando::RUN,
                AimPose::DiagonalUp | AimPose::Up => commando::RUN_UP,
                AimPose::DiagonalDown | AimPose::Down => commando::RUN_DOWN,
            };
            frame(row, player.anim as usize)
        } else {
            player.anim += dt * 7.0;
            let row = if pose == AimPose::Up {
                commando::IDLE_UP
            } else {
                commando::IDLE
            };
            frame(row, player.anim as usize)
        };
        set_frame(&mut sprite, index);
        let flip = player.facing < 0.0;
        if sprite.flip_x != flip {
            sprite.flip_x = flip;
        }

        player.cooldown = (player.cooldown - dt).max(0.0);
        if controls.fire(player.index) && player.cooldown <= 0.0 {
            let in_flight = shots
                .iter()
                .filter(|shot| shot.owner == player.index)
                .count();
            if in_flight < player.weapon.max_shots() {
                let offset = if spinning {
                    aim * 14.0
                } else {
                    let drawn = pose.muzzle();
                    Vec2::new(drawn.x * player.facing, drawn.y)
                };
                let muzzle = pos + offset;
                weapons::fire(
                    &mut commands,
                    &sprites,
                    muzzle,
                    aim,
                    player.weapon,
                    player.index,
                );
                player.cooldown = player.weapon.cooldown();
                fx::muzzle(&mut commands, &sprites, muzzle, aim);
                sounds.write(match player.weapon {
                    Weapon::Laser => SoundEffect::Laser,
                    Weapon::Missile => SoundEffect::Missile,
                    Weapon::Spread => SoundEffect::Spread,
                    _ => SoundEffect::Shot,
                });
            }
        }

        // Invincibility blink.
        *visibility = if player.invuln > 0.0 && (player.invuln * 18.0) as i32 % 2 == 0 {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
    }
}

fn player_hits(
    mut commands: Commands,
    mut hits: MessageReader<PlayerHit>,
    sprites: Res<SpriteAssets>,
    mut sounds: MessageWriter<SoundEffect>,
    mut rumbles: MessageWriter<Rumble>,
    mut players: Query<(&mut Player, &mut Transform, &mut Sprite, &mut Visibility)>,
) {
    for hit in hits.read() {
        let Ok((mut player, mut transform, mut sprite, mut visibility)) =
            players.get_mut(hit.entity)
        else {
            continue;
        };
        if player.dead {
            continue;
        }
        if !hit.force && player.invuln > 0.0 {
            continue;
        }
        let pos = transform.translation.truncate();
        fx::explosion(&mut commands, &sprites, pos + Vec2::new(0.0, 6.0), 16.0);
        sounds.write(SoundEffect::Death);
        rumbles.write(Rumble::new(player.index, 0.9, 0.6, 420));
        player.lives = player.lives.saturating_sub(1);
        player.dead = true;
        player.death = 0.0;
        player.respawn = 1.5;
        player.invuln = 0.0;
        player.weapon = Weapon::Rifle;
        // Blown backwards off the feet (pits just keep swallowing the body).
        player.vel = if hit.force {
            Vec2::ZERO
        } else {
            Vec2::new(-player.facing * 70.0, 220.0)
        };
        player.aim = Vec2::X;
        player.spin = false;
        set_frame(&mut sprite, frame(commando::DEATH, 0));
        *visibility = if hit.force {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
        transform.translation.z = 1.5;
    }
}

fn player_timers(
    time: Res<Time>,
    terrain: Res<Terrain>,
    camera: Res<GameCamera>,
    mut players: Query<(&mut Player, &mut Transform, &mut Sprite, &mut Visibility)>,
) {
    let dt = time.delta_secs();
    for (mut player, mut transform, mut sprite, mut visibility) in &mut players {
        player.invuln = (player.invuln - dt).max(0.0);
        if !player.dead {
            continue;
        }
        player.death += dt;
        if player.death < DEATH_SHOWN {
            // The body falls onto the terrain while the death row plays.
            let mut pos = transform.translation.truncate();
            let mut vel = player.vel;
            vel.y = (vel.y - GRAVITY * dt.min(0.05)).max(-MAX_FALL);
            if physics::move_body(&mut pos, &mut vel, HALF, &terrain.0, dt.min(0.05)) {
                vel.x = 0.0;
            }
            player.vel = vel;
            transform.translation.x = pos.x;
            transform.translation.y = pos.y;
            let step = ((player.death * 10.0) as usize).min(7);
            set_frame(&mut sprite, frame(commando::DEATH, step));
            let fading = player.death > DEATH_SHOWN - 0.4 && (player.death * 16.0) as i32 % 2 == 0;
            *visibility = if pos.y < KILL_Y || fading {
                Visibility::Hidden
            } else {
                Visibility::Visible
            };
        } else {
            *visibility = Visibility::Hidden;
        }
        if player.lives == 0 {
            continue;
        }
        player.respawn = (player.respawn - dt).max(0.0);
        if player.respawn > 0.0 {
            continue;
        }
        let point = level::respawn_point(&terrain.0, camera.left() + 80.0);
        transform.translation.x = point.x;
        transform.translation.y = point.y;
        transform.translation.z = 2.0;
        player.vel = Vec2::ZERO;
        player.dead = false;
        player.invuln = 2.4;
        player.cooldown = 0.0;
        player.grounded = false;
        player.spin = false;
        player.facing = 1.0;
        player.aim = Vec2::X;
        sprite.flip_x = false;
        set_frame(&mut sprite, frame(commando::IDLE, 0));
        *visibility = Visibility::Visible;
    }
}

fn game_over_check(
    time: Res<Time>,
    players: Query<&Player>,
    mut over: ResMut<RunOver>,
    mut next: ResMut<NextState<GamePhase>>,
) {
    let count = players.iter().count();
    let any_alive = players.iter().any(|player| player.lives > 0);
    if count > 0 && !any_alive {
        over.timer += time.delta_secs();
        if over.timer > 1.6 {
            next.set(GamePhase::GameOver);
        }
    } else {
        over.timer = 0.0;
    }
}
