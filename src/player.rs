//! The two commandos: platforming, eight-way aiming, weapons, death and
//! respawns.

use bevy::prelude::*;

use crate::AppSystems;
use crate::art::SpriteAssets;
use crate::audio::SoundEffect;
use crate::camera::GameCamera;
use crate::fx;
use crate::input::{Controls, Rumble};
use crate::level::{self, KILL_Y, Terrain};
use crate::physics;
use crate::state::{GamePhase, RunScoped, Session};
use crate::weapons::{self, Shot, Weapon};

pub const PLAYER_SIZE: Vec2 = Vec2::new(24.0, 40.0);
const HALF: Vec2 = Vec2::new(12.0, 20.0);
const SPEED: f32 = 168.0;
const JUMP: f32 = 480.0;
const GRAVITY: f32 = 1050.0;
const MAX_FALL: f32 = 900.0;
const START_LIVES: u32 = 3;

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
        }
    }
}

/// The rifle sprite that rotates to the player's aim.
#[derive(Component)]
pub struct Gun {
    pub owner: Entity,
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
        )
        .add_systems(Update, update_guns.in_set(AppSystems::Presentation));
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
    let entity = commands
        .spawn((
            RunScoped,
            Player::new(index, character),
            Sprite {
                image: sprites.players[character][0].clone(),
                custom_size: Some(PLAYER_SIZE),
                ..default()
            },
            Transform::from_xyz(position.x, position.y, 2.0),
        ))
        .id();
    commands.spawn((
        RunScoped,
        Gun { owner: entity },
        Sprite {
            image: sprites.gun.clone(),
            custom_size: Some(Vec2::new(24.0, 8.0)),
            ..default()
        },
        Transform::from_xyz(position.x, position.y, 2.2),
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
            sounds.write(SoundEffect::Jump);
        }

        let grounded = physics::move_body(&mut pos, &mut vel, HALF, &terrain.0, dt);
        player.grounded = grounded;
        if grounded {
            player.coyote = 0.1;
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

        let frame = if !grounded {
            3
        } else if vx.abs() > 1.0 {
            player.anim += dt * 9.0;
            1 + (player.anim as usize % 2)
        } else {
            0
        };
        sprite.image = sprites.players[player.character][frame].clone();
        sprite.flip_x = player.facing < 0.0;

        player.cooldown = (player.cooldown - dt).max(0.0);
        if controls.fire(player.index) && player.cooldown <= 0.0 {
            let in_flight = shots
                .iter()
                .filter(|shot| shot.owner == player.index)
                .count();
            if in_flight < player.weapon.max_shots() {
                let muzzle = pos + Vec2::new(0.0, 6.0) + aim * 20.0;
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
        fx::explosion(&mut commands, &sprites, pos, 44.0);
        sounds.write(SoundEffect::Death);
        rumbles.write(Rumble::new(player.index, 0.9, 0.6, 420));
        player.lives = player.lives.saturating_sub(1);
        player.dead = true;
        player.respawn = 1.5;
        player.invuln = 0.0;
        player.weapon = Weapon::Rifle;
        player.vel = Vec2::ZERO;
        player.aim = Vec2::X;
        sprite.flip_x = false;
        *visibility = Visibility::Hidden;
        transform.translation.z = 1.5;
    }
}

fn player_timers(
    time: Res<Time>,
    terrain: Res<Terrain>,
    camera: Res<GameCamera>,
    sprites: Res<SpriteAssets>,
    mut players: Query<(&mut Player, &mut Transform, &mut Sprite, &mut Visibility)>,
) {
    let dt = time.delta_secs();
    for (mut player, mut transform, mut sprite, mut visibility) in &mut players {
        player.invuln = (player.invuln - dt).max(0.0);
        if !player.dead {
            continue;
        }
        if player.lives == 0 {
            *visibility = Visibility::Hidden;
            continue;
        }
        player.respawn = (player.respawn - dt).max(0.0);
        if player.respawn > 0.0 {
            *visibility = Visibility::Hidden;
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
        player.facing = 1.0;
        player.aim = Vec2::X;
        sprite.image = sprites.players[player.character][0].clone();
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

fn update_guns(
    players: Query<(&Player, &Transform, &Visibility), (With<Player>, Without<Gun>)>,
    mut guns: Query<(&Gun, &mut Transform, &mut Visibility), (With<Gun>, Without<Player>)>,
) {
    for (gun, mut transform, mut visibility) in &mut guns {
        let Ok((player, player_transform, player_visibility)) = players.get(gun.owner) else {
            *visibility = Visibility::Hidden;
            continue;
        };
        *visibility = player_visibility.clone();
        if player.dead {
            continue;
        }
        let shoulder = player_transform.translation.truncate() + Vec2::new(0.0, 7.0);
        let pos = shoulder + player.aim * 12.0;
        transform.translation.x = pos.x;
        transform.translation.y = pos.y;
        transform.rotation = Quat::from_rotation_z(player.aim.to_angle());
    }
}
