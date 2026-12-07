//! Enemy soldiers, snipers, turret cannons, running dogs and war drones,
//! plus the flying weapon pods.

use bevy::ecs::query::QueryFilter;
use bevy::prelude::*;

use crate::AppSystems;
use crate::art::{Animation, SpriteAssets, frame, projectile, set_frame, sniper, soldier, turret};
use crate::camera::GameCamera;
use crate::level::{KILL_Y, PendingSpawns, SpawnDef, Terrain};
use crate::physics;
use crate::player::Player;
use crate::state::RunScoped;
use crate::weapons::Weapon;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnemyKind {
    Runner,
    Sniper,
    Turret,
    Dog,
    Drone,
}

impl EnemyKind {
    pub fn hp(self) -> i32 {
        match self {
            EnemyKind::Runner => 2,
            EnemyKind::Sniper => 2,
            EnemyKind::Turret => 5,
            EnemyKind::Dog => 1,
            EnemyKind::Drone => 3,
        }
    }

    pub fn half(self) -> Vec2 {
        match self {
            EnemyKind::Runner => Vec2::new(10.0, 19.0),
            EnemyKind::Sniper => Vec2::new(11.0, 17.0),
            EnemyKind::Turret => Vec2::new(15.0, 12.0),
            EnemyKind::Dog => Vec2::new(16.0, 9.0),
            EnemyKind::Drone => Vec2::new(15.0, 8.0),
        }
    }
}

#[derive(Component)]
pub struct Enemy {
    pub kind: EnemyKind,
    pub hp: i32,
    pub vel: Vec2,
    pub timer: f32,
    pub anim: f32,
    pub grounded: bool,
    pub aim: f32,
    pub flash: f32,
    pub burst: i32,
    pub home: Vec2,
    pub phase: f32,
    /// Seconds left showing a sniper's firing frame.
    pub pose: f32,
}

#[derive(Component)]
pub struct TurretBarrel {
    pub owner: Entity,
}

#[derive(Component)]
pub struct EnemyShot {
    pub vel: Vec2,
    pub gravity: f32,
}

/// A flying weapon capsule; shoot it to drop its icon.
#[derive(Component)]
pub struct Pod {
    pub weapon: Weapon,
}

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (spawn_triggers, enemy_ai, turret_ai, despawn_far).in_set(AppSystems::Simulation),
    );
}

fn spawn_triggers(
    mut commands: Commands,
    sprites: Res<SpriteAssets>,
    camera: Res<GameCamera>,
    pending: Option<ResMut<PendingSpawns>>,
) {
    let Some(mut pending) = pending else {
        return;
    };
    let right = camera.right();
    pending.enemies.retain(|def| {
        if right >= def.x - 380.0 {
            spawn_enemy(&mut commands, &sprites, *def);
            false
        } else {
            true
        }
    });
    pending.pods.retain(|def| {
        if right >= def.trigger {
            spawn_pod(&mut commands, &sprites, def.weapon, right + 90.0);
            false
        } else {
            true
        }
    });
}

fn spawn_enemy(commands: &mut Commands, sprites: &SpriteAssets, def: SpawnDef) {
    let half = def.kind.half();
    let base = match def.kind {
        EnemyKind::Drone => Vec2::new(def.x, def.y),
        EnemyKind::Turret => Vec2::new(def.x, def.y + half.y),
        _ => Vec2::new(def.x, def.y + half.y),
    };
    let mut sprite = match def.kind {
        EnemyKind::Runner => sprites.soldier.sprite(frame(soldier::RUN, 0)),
        EnemyKind::Sniper => sprites.sniper.sprite(frame(sniper::AIM, 5)),
        EnemyKind::Turret => sprites.turret.sprite(frame(turret::IDLE, 0)),
        EnemyKind::Dog => sprites.dog.sprite(0),
        EnemyKind::Drone => sprites.drone.sprite(0),
    };
    sprite.flip_x = matches!(def.kind, EnemyKind::Sniper | EnemyKind::Runner);
    // Loop the idle machines from a position-based offset so neighbours
    // don't animate in lockstep.
    let stagger = (def.x * 0.013).fract();
    let entity = commands
        .spawn((
            RunScoped,
            Enemy {
                kind: def.kind,
                hp: def.kind.hp(),
                vel: Vec2::ZERO,
                timer: 1.0,
                anim: 0.0,
                grounded: false,
                aim: std::f32::consts::PI,
                flash: 0.0,
                burst: 0,
                home: base,
                phase: 0.7,
                pose: 0.0,
            },
            sprite,
            Transform::from_xyz(base.x, base.y, 1.9),
        ))
        .id();

    match def.kind {
        EnemyKind::Turret => {
            commands
                .entity(entity)
                .insert(Animation::looping(frame(turret::IDLE, 0), 8, 6.0).offset(stagger));
            commands.spawn((
                RunScoped,
                TurretBarrel { owner: entity },
                sprites
                    .turret
                    .sprite(turret_gun_frame(std::f32::consts::PI)),
                Transform::from_xyz(base.x, base.y, 2.0),
            ));
        }
        EnemyKind::Drone => {
            commands
                .entity(entity)
                .insert(Animation::looping(0, 8, 16.0).offset(stagger));
        }
        _ => {}
    }
}

/// The turret gun frame closest to `angle` (radians, counter-clockwise from
/// facing right).
fn turret_gun_frame(angle: f32) -> usize {
    let steps = turret::DIRECTIONS as f32;
    let k = (angle / std::f32::consts::TAU * steps).round() as i32;
    frame(turret::GUN, 0) + k.rem_euclid(turret::DIRECTIONS as i32) as usize
}

/// The sniper aim column closest to `degrees` above the horizontal.
fn sniper_column(degrees: f32) -> usize {
    sniper::ANGLES
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| {
            (*a - degrees)
                .abs()
                .partial_cmp(&(*b - degrees).abs())
                .unwrap()
        })
        .map_or(5, |(index, _)| index)
}

fn spawn_pod(commands: &mut Commands, sprites: &SpriteAssets, weapon: Weapon, x: f32) {
    let row = weapon.pod_index();
    commands.spawn((
        RunScoped,
        Pod { weapon },
        sprites.pod.sprite(frame(row, 0)),
        Animation::looping(frame(row, 0), 8, 12.0),
        Transform::from_xyz(x, 110.0, 2.5),
    ));
}

fn nearest_target<F: QueryFilter>(
    players: &Query<(&Player, &Transform), F>,
    from: Vec2,
) -> Option<Vec2> {
    players
        .iter()
        .filter(|(player, _)| player.lives > 0 && !player.dead)
        .map(|(_, transform)| transform.translation.truncate())
        .min_by(|a, b| {
            a.distance_squared(from)
                .partial_cmp(&b.distance_squared(from))
                .unwrap()
        })
}

fn fire_at(
    commands: &mut Commands,
    sprites: &SpriteAssets,
    from: Vec2,
    target: Vec2,
    speed: f32,
    gravity: f32,
) {
    let direction = (target - from).normalize_or_zero();
    commands.spawn((
        RunScoped,
        EnemyShot {
            vel: direction * speed,
            gravity,
        },
        sprites.projectiles.sprite(frame(projectile::ENEMY, 0)),
        Animation::looping(frame(projectile::ENEMY, 0), 8, 20.0),
        Transform::from_xyz(from.x, from.y, 3.0),
    ));
}

fn enemy_ai(
    mut commands: Commands,
    time: Res<Time>,
    terrain: Res<Terrain>,
    sprites: Res<SpriteAssets>,
    players: Query<(&Player, &Transform), Without<Enemy>>,
    mut enemies: Query<
        (&mut Enemy, &mut Transform, &mut Sprite),
        (With<Enemy>, Without<TurretBarrel>),
    >,
) {
    let dt = time.delta_secs().min(0.05);
    for (mut enemy, mut transform, mut sprite) in &mut enemies {
        if enemy.kind == EnemyKind::Turret {
            continue;
        }
        let mut pos = transform.translation.truncate();
        let target = nearest_target(&players, pos);

        match enemy.kind {
            EnemyKind::Runner => {
                let dir = target.map_or(-1.0, |target| if target.x < pos.x { -1.0 } else { 1.0 });
                enemy.vel.x = dir * 82.0;
                enemy.vel.y = (enemy.vel.y - 1150.0 * dt).max(-900.0);
                let half = enemy.kind.half();
                let grounded = physics::move_body(&mut pos, &mut enemy.vel, half, &terrain.0, dt);
                enemy.grounded = grounded;
                sprite.flip_x = dir < 0.0;
                enemy.anim += dt * 13.0;
                let row = if grounded { soldier::RUN } else { soldier::AIR };
                set_frame(&mut sprite, frame(row, enemy.anim as usize));

                enemy.timer -= dt;
                if enemy.timer <= 0.0 {
                    if let Some(target) = target {
                        if pos.distance(target) < 430.0 {
                            fire_at(
                                &mut commands,
                                &sprites,
                                pos + Vec2::new(0.0, 4.0),
                                target + Vec2::new(0.0, 4.0),
                                225.0,
                                0.0,
                            );
                        }
                    }
                    enemy.timer = 1.7;
                }
                enemy.phase -= dt;
                if grounded
                    && enemy.phase <= 0.0
                    && target.is_some_and(|target| {
                        target.y > pos.y + 24.0 && target.distance(pos) < 240.0
                    })
                {
                    enemy.vel.y = 340.0;
                    enemy.phase = 1.5;
                }
            }
            EnemyKind::Sniper => {
                sprite.flip_x = target.is_some_and(|target| target.x < pos.x);
                let facing = if sprite.flip_x { -1.0 } else { 1.0 };
                enemy.pose = (enemy.pose - dt).max(0.0);
                if let Some(target) = target {
                    let to = target - pos;
                    let column = sniper_column(to.y.atan2(to.x.abs()).to_degrees());
                    let row = if enemy.pose > 0.0 {
                        sniper::FIRE
                    } else {
                        sniper::AIM
                    };
                    set_frame(&mut sprite, frame(row, column));
                    let (mx, my) = sniper::MUZZLES[column];
                    let muzzle = pos + Vec2::new(mx * facing, my);
                    let distance = pos.distance(target);
                    if enemy.flash > 0.0 {
                        enemy.flash -= dt;
                        sprite.color = if (enemy.flash * 22.0) as i32 % 2 == 0 {
                            Color::srgb(1.0, 0.62, 0.5)
                        } else {
                            Color::WHITE
                        };
                        if enemy.flash <= 0.0 {
                            fire_at(&mut commands, &sprites, muzzle, target, 370.0, 0.0);
                            sprite.color = Color::WHITE;
                            enemy.timer = 2.3;
                            enemy.pose = 0.18;
                        }
                    } else if distance < 480.0 {
                        enemy.timer -= dt;
                        if enemy.timer <= 0.0 {
                            enemy.flash = 0.85;
                        }
                    }
                }
            }
            EnemyKind::Dog => {
                let dir = target.map_or(-1.0, |target| if target.x < pos.x { -1.0 } else { 1.0 });
                enemy.vel.x = dir * 215.0;
                enemy.vel.y = (enemy.vel.y - 1150.0 * dt).max(-900.0);
                let half = enemy.kind.half();
                let grounded = physics::move_body(&mut pos, &mut enemy.vel, half, &terrain.0, dt);
                enemy.grounded = grounded;
                sprite.flip_x = dir < 0.0;
                enemy.anim += dt * 16.0;
                set_frame(&mut sprite, enemy.anim as usize % 8);
            }
            EnemyKind::Drone => {
                enemy.phase += dt;
                let target = target.unwrap_or(pos);
                let drift = (target.x - pos.x).clamp(-1.0, 1.0) * 34.0;
                pos.x += drift * dt;
                pos.y = enemy.home.y + (enemy.phase * 2.1).sin() * 11.0;
                sprite.flip_x = target.x < pos.x;

                enemy.timer -= dt;
                if enemy.timer <= 0.0 {
                    if pos.distance(target) < 520.0 {
                        fire_at(
                            &mut commands,
                            &sprites,
                            pos + Vec2::new(0.0, -6.0),
                            target,
                            245.0,
                            0.0,
                        );
                    }
                    enemy.timer = 1.8;
                }
            }
            EnemyKind::Turret => {}
        }

        transform.translation.x = pos.x;
        transform.translation.y = pos.y;
    }
}

fn turret_ai(
    mut commands: Commands,
    time: Res<Time>,
    sprites: Res<SpriteAssets>,
    players: Query<(&Player, &Transform), (With<Player>, Without<Enemy>, Without<TurretBarrel>)>,
    mut turrets: Query<(Entity, &mut Enemy, &Transform), (With<Enemy>, Without<TurretBarrel>)>,
    mut barrels: Query<
        (&TurretBarrel, &mut Transform, &mut Sprite),
        (With<TurretBarrel>, Without<Enemy>),
    >,
) {
    let dt = time.delta_secs().min(0.05);
    let mut aims: Vec<(Entity, Vec2, f32)> = Vec::new();

    for (entity, mut enemy, transform) in &mut turrets {
        if enemy.kind != EnemyKind::Turret {
            continue;
        }
        let pos = transform.translation.truncate();
        let Some(target) = nearest_target(&players, pos) else {
            continue;
        };
        let desired = (target - pos).to_angle();
        enemy.aim = rotate_toward(enemy.aim, desired, 4.0 * dt);
        enemy.timer -= dt;
        if enemy.burst > 0 {
            enemy.phase -= dt;
            if enemy.phase <= 0.0 {
                let direction = Vec2::from_angle(enemy.aim);
                // The gun pivots 2px above the base centre.
                let pivot = pos + Vec2::new(0.0, 2.0);
                fire_at(
                    &mut commands,
                    &sprites,
                    pivot + direction * 18.0,
                    pivot + direction * 80.0,
                    280.0,
                    0.0,
                );
                enemy.burst -= 1;
                enemy.phase = 0.16;
            }
        } else if enemy.timer <= 0.0 && pos.distance(target) < 430.0 {
            enemy.burst = 3;
            enemy.phase = 0.0;
            enemy.timer = 2.6;
        }
        aims.push((entity, pos, enemy.aim));
    }

    for (barrel, mut transform, mut sprite) in &mut barrels {
        if let Some((_, pos, aim)) = aims.iter().find(|(owner, _, _)| *owner == barrel.owner) {
            transform.translation.x = pos.x;
            transform.translation.y = pos.y;
            set_frame(&mut sprite, turret_gun_frame(*aim));
        }
    }
}

fn rotate_toward(current: f32, target: f32, max_step: f32) -> f32 {
    let mut delta = (target - current + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
        - std::f32::consts::PI;
    if delta.abs() > max_step {
        delta = max_step * delta.signum();
    }
    current + delta
}

fn despawn_far(
    mut commands: Commands,
    camera: Res<GameCamera>,
    enemies: Query<(Entity, &Transform, &Enemy)>,
    barrels: Query<(Entity, &TurretBarrel)>,
) {
    for (entity, transform, enemy) in &enemies {
        let pos = transform.translation;
        let behind = pos.x < camera.left() - 160.0;
        let fallen = pos.y < KILL_Y && enemy.kind != EnemyKind::Drone;
        if behind || fallen {
            commands.entity(entity).despawn();
        }
    }
    for (entity, barrel) in &barrels {
        if enemies.get(barrel.owner).is_err() {
            commands.entity(entity).despawn();
        }
    }
}
