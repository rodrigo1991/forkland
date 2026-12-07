//! Stage 1 boss: a Red Falks gunship helicopter. It sweeps in over the
//! Costanera plateau, hovers above the arena and unloads aimed bursts, fans
//! and bombs until it goes down in a chain of explosions.

use bevy::color::Alpha;
use bevy::prelude::*;

use crate::AppSystems;
use crate::art::SpriteAssets;
use crate::audio::SoundEffect;
use crate::camera::GameCamera;
use crate::enemies::EnemyShot;
use crate::input::Rumble;
use crate::level::BOSS_TRIGGER;
use crate::player::Player;
use crate::state::{GamePhase, RunScoped};

const MAX_HP: i32 = 58;
const HOVER_Y: f32 = 222.0;

#[derive(Component)]
pub struct Boss {
    pub hp: i32,
    pub max_hp: i32,
    pub dead: bool,
    pub death_timer: f32,
    pub flash: f32,
    pub timer: f32,
    pub burst: i32,
    pub burst_timer: f32,
    pub attack: i32,
    pub entered: bool,
    pub boom_timer: f32,
}

#[derive(Component)]
pub struct BossRotor {
    pub owner: Entity,
}

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (spawn_boss, boss_ai).chain().in_set(AppSystems::Simulation),
    );
}

fn spawn_boss(
    mut commands: Commands,
    camera: Res<GameCamera>,
    sprites: Res<SpriteAssets>,
    bosses: Query<Entity, With<Boss>>,
    mut sounds: MessageWriter<SoundEffect>,
    mut rumbles: MessageWriter<Rumble>,
) {
    if !bosses.is_empty() || camera.right() < BOSS_TRIGGER {
        return;
    }
    let start = Vec2::new(camera.right() + 150.0, HOVER_Y + 40.0);
    let entity = commands
        .spawn((
            RunScoped,
            Boss {
                hp: MAX_HP,
                max_hp: MAX_HP,
                dead: false,
                death_timer: 0.0,
                flash: 0.0,
                timer: 1.4,
                burst: 0,
                burst_timer: 0.0,
                attack: 0,
                entered: false,
                boom_timer: 0.0,
            },
            Sprite {
                image: sprites.heli.clone(),
                custom_size: Some(Vec2::new(128.0, 52.0)),
                ..default()
            },
            Transform::from_xyz(start.x, start.y, 2.4),
        ))
        .id();
    commands.spawn((
        RunScoped,
        BossRotor { owner: entity },
        Sprite {
            image: sprites.rotor.clone(),
            custom_size: Some(Vec2::new(150.0, 6.0)),
            color: Color::srgba(0.35, 0.38, 0.40, 0.85),
            ..default()
        },
        Transform::from_xyz(start.x, start.y + 26.0, 2.5),
    ));
    sounds.write(SoundEffect::BossArrival);
    rumbles.write(Rumble::new(0, 0.45, 0.35, 700));
}

fn nearest_player(
    players: &Query<(&Player, &Transform), (With<Player>, Without<Boss>, Without<BossRotor>)>,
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

#[allow(clippy::too_many_arguments)]
fn boss_ai(
    mut commands: Commands,
    time: Res<Time>,
    mut camera: ResMut<GameCamera>,
    sprites: Res<SpriteAssets>,
    mut sounds: MessageWriter<SoundEffect>,
    mut rumbles: MessageWriter<Rumble>,
    mut next: ResMut<NextState<GamePhase>>,
    players: Query<(&Player, &Transform), (With<Player>, Without<Boss>, Without<BossRotor>)>,
    mut bosses: Query<
        (Entity, &mut Boss, &mut Transform, &mut Sprite),
        (With<Boss>, Without<Player>, Without<BossRotor>),
    >,
    mut rotors: Query<
        (Entity, &BossRotor, &mut Transform, &mut Sprite),
        (With<BossRotor>, Without<Boss>, Without<Player>),
    >,
) {
    let dt = time.delta_secs().min(0.05);
    let t = time.elapsed_secs();
    let mut anchors: Vec<(Entity, Vec2)> = Vec::new();

    for (entity, mut boss, mut transform, mut sprite) in &mut bosses {
        let mut pos = transform.translation.truncate();

        if boss.dead {
            boss.death_timer -= dt;
            boss.boom_timer -= dt;
            boss.flash = 0.0;
            sprite.color = Color::srgba(0.45, 0.42, 0.40, 1.0);
            transform.rotation =
                Quat::from_rotation_z((t * 1.6).sin() * 0.18 * boss.death_timer.max(0.0));
            pos.y -= 22.0 * dt;
            transform.translation.x = pos.x;
            transform.translation.y = pos.y;
            anchors.push((entity, pos));

            if boss.boom_timer <= 0.0 {
                boss.boom_timer = 0.11;
                let seed = t * 37.0 + boss.death_timer * 13.0;
                let offset = Vec2::new(
                    ((seed.sin() * 43_758.5).fract() * 2.0 - 1.0) * 52.0,
                    ((seed.cos() * 31_337.5).fract() * 2.0 - 1.0) * 22.0,
                );
                crate::fx::explosion(
                    &mut commands,
                    &sprites,
                    pos + offset,
                    24.0 + (seed.sin().abs()) * 26.0,
                );
                sounds.write(SoundEffect::Boom);
                camera.shake(3.0);
            }

            if boss.death_timer <= 0.0 {
                crate::fx::explosion(&mut commands, &sprites, pos, 120.0);
                sounds.write(SoundEffect::Boom);
                sounds.write(SoundEffect::Victory);
                rumbles.write(Rumble::new(0, 1.0, 0.9, 900));
                commands.entity(entity).despawn();
                for (rotor_entity, rotor, _, _) in rotors.iter_mut() {
                    if rotor.owner == entity {
                        commands.entity(rotor_entity).despawn();
                    }
                }
                next.set(GamePhase::Victory);
            }
            continue;
        }

        boss.flash = (boss.flash - dt).max(0.0);
        sprite.color = if boss.flash > 0.0 {
            Color::srgb(1.0, 0.72, 0.6)
        } else {
            Color::WHITE
        };

        // Sweep in from the right, then hold station above the arena.
        let station = Vec2::new(
            camera.x + 105.0 + (t * 0.7).sin() * 82.0,
            HOVER_Y + (t * 1.25).sin() * 22.0,
        );
        if !boss.entered {
            let delta = station - pos;
            let step = delta.normalize_or_zero() * 190.0 * dt;
            pos += if step.length() > delta.length() {
                delta
            } else {
                step
            };
            if pos.distance(station) < 30.0 {
                boss.entered = true;
                boss.timer = 0.9;
            }
        } else {
            pos = pos.lerp(station, (2.6 * dt).min(1.0));
        }
        transform.translation.x = pos.x;
        transform.translation.y = pos.y;
        anchors.push((entity, pos));

        if !boss.entered {
            continue;
        }

        let target = nearest_player(&players, pos);
        if boss.burst > 0 {
            boss.burst_timer -= dt;
            if boss.burst_timer <= 0.0 {
                boss.burst_timer = 0.15;
                boss.burst -= 1;
                if let Some(target) = target {
                    fire_aimed(&mut commands, &sprites, pos, target, 300.0);
                    sounds.write(SoundEffect::Shot);
                }
            }
        } else {
            boss.timer -= dt;
            if boss.timer <= 0.0 {
                boss.attack = (boss.attack + 1) % 3;
                match boss.attack {
                    0 => {
                        boss.burst = 3;
                        boss.burst_timer = 0.0;
                        boss.timer = 2.4;
                    }
                    1 => {
                        if let Some(target) = target {
                            fire_fan(&mut commands, &sprites, pos, target);
                            sounds.write(SoundEffect::Spread);
                        }
                        boss.timer = 2.6;
                    }
                    _ => {
                        drop_bombs(&mut commands, &sprites, pos);
                        sounds.write(SoundEffect::Missile);
                        boss.timer = 2.8;
                    }
                }
            }
        }
    }

    for (_rotor_entity, rotor, mut transform, mut sprite) in &mut rotors {
        if let Some((_, pos)) = anchors.iter().find(|(owner, _)| *owner == rotor.owner) {
            transform.translation.x = pos.x;
            transform.translation.y = pos.y + 26.0;
            let blur = 0.82 + 0.18 * (t * 58.0).sin().abs();
            sprite.custom_size = Some(Vec2::new(150.0 * blur, 6.0));
            sprite.color.set_alpha(0.6 + 0.3 * (t * 41.0).sin().abs());
        }
    }
}

fn fire_aimed(
    commands: &mut Commands,
    sprites: &SpriteAssets,
    from: Vec2,
    target: Vec2,
    speed: f32,
) {
    let direction = (target - from).normalize_or_zero();
    commands.spawn((
        RunScoped,
        EnemyShot {
            vel: direction * speed,
            gravity: 0.0,
        },
        Sprite {
            image: sprites.enemy_bullet.clone(),
            custom_size: Some(Vec2::splat(9.0)),
            ..default()
        },
        Transform::from_xyz(from.x, from.y - 14.0, 3.0),
    ));
}

fn fire_fan(commands: &mut Commands, sprites: &SpriteAssets, from: Vec2, target: Vec2) {
    let base = (target - from).to_angle();
    for index in 0..5 {
        let offset = (index as f32 - 2.0) * 0.16;
        let direction = Vec2::from_angle(base + offset);
        commands.spawn((
            RunScoped,
            EnemyShot {
                vel: direction * 240.0,
                gravity: 0.0,
            },
            Sprite {
                image: sprites.enemy_bullet.clone(),
                custom_size: Some(Vec2::splat(8.0)),
                color: Color::srgb(1.0, 0.78, 0.55),
                ..default()
            },
            Transform::from_xyz(from.x, from.y - 12.0, 3.0),
        ));
    }
}

fn drop_bombs(commands: &mut Commands, sprites: &SpriteAssets, from: Vec2) {
    for index in 0..2 {
        let direction = Vec2::new((index as f32 - 0.5) * 0.35, -1.0).normalize();
        commands.spawn((
            RunScoped,
            EnemyShot {
                vel: direction * 130.0,
                gravity: 420.0,
            },
            Sprite {
                image: sprites.fireball.clone(),
                custom_size: Some(Vec2::splat(18.0)),
                ..default()
            },
            Transform::from_xyz(from.x + (index as f32 - 0.5) * 40.0, from.y - 20.0, 3.0),
        ));
    }
}
