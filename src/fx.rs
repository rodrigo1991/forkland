//! Explosions, sparks, muzzle flashes, falling soldiers and turret wrecks.

use bevy::color::Alpha;
use bevy::prelude::*;

use crate::AppSystems;
use crate::art::{Animation, Sheet, SpriteAssets, frame, sparks, turret};
use crate::level::{KILL_Y, Terrain};
use crate::physics;
use crate::state::RunScoped;

#[derive(Component)]
struct Explosion {
    life: f32,
}

#[derive(Component)]
struct Spark {
    vel: Vec2,
    life: f32,
    max_life: f32,
    gravity: f32,
}

#[derive(Component)]
struct Muzzle {
    life: f32,
}

/// A soldier knocked off his feet: falls onto the terrain, then blinks out.
#[derive(Component)]
struct Corpse {
    vel: Vec2,
    half: Vec2,
    life: f32,
}

const EXPLOSION_LIFE: f32 = 0.5;
const IMPACT_LIFE: f32 = 0.25;
const MUZZLE_LIFE: f32 = 0.06;
const CORPSE_LIFE: f32 = 1.4;

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (update_fx, update_corpses).in_set(AppSystems::Simulation),
    );
}

fn hash(seed: f32) -> f32 {
    ((seed.sin() * 43_758.545).fract() * 2.0 - 1.0).abs()
}

/// A fireball (a spark burst for small hits) plus flying embers.
pub fn explosion(commands: &mut Commands, sprites: &SpriteAssets, pos: Vec2, size: f32) {
    let small = size < 20.0;
    let (sprite, animation, life) = if small {
        let mut sprite = sprites.sparks.sprite(frame(sparks::IMPACT, 0));
        sprite.custom_size = Some(Vec2::splat((size * 1.6).max(16.0)));
        (
            sprite,
            Animation::once(frame(sparks::IMPACT, 0), 8, 8.0 / IMPACT_LIFE),
            IMPACT_LIFE,
        )
    } else {
        let mut sprite = sprites.explosion.sprite(0);
        sprite.custom_size = Some(Vec2::splat(size * 1.6));
        (
            sprite,
            Animation::once(0, 16, 16.0 / EXPLOSION_LIFE),
            EXPLOSION_LIFE,
        )
    };
    commands.spawn((
        RunScoped,
        Explosion { life },
        sprite,
        animation,
        Transform::from_xyz(pos.x, pos.y, 6.0),
    ));
    let embers = if small { 3 } else { 8 };
    for index in 0..embers {
        let angle = hash(pos.x + index as f32 * 3.7) * std::f32::consts::TAU;
        let speed = 70.0 + hash(pos.y + index as f32 * 7.1) * 220.0;
        let life = 0.25 + hash(pos.x + index as f32 * 1.3) * 0.35;
        let color = if index % 2 == 0 {
            Color::srgba(1.0, 0.9, 0.6, 1.0)
        } else {
            Color::srgba(1.0, 0.62, 0.35, 1.0)
        };
        let mut sprite = sprites.sparks.sprite(frame(sparks::EMBER, index));
        sprite.color = color;
        commands.spawn((
            RunScoped,
            Spark {
                vel: Vec2::from_angle(angle) * speed,
                life,
                max_life: life,
                gravity: 260.0,
            },
            sprite,
            Animation::looping(frame(sparks::EMBER, 0), 8, 24.0).offset(index as f32 * 0.07),
            Transform::from_xyz(pos.x, pos.y, 6.5),
        ));
    }
}

/// Short bright flash at the muzzle, pointing along the aim.
pub fn muzzle(commands: &mut Commands, sprites: &SpriteAssets, pos: Vec2, aim: Vec2) {
    // The flash is drawn from the left edge of its cell; shift it so that
    // edge sits on the muzzle once rotated.
    let pos = pos + aim * 5.5;
    let variant = (hash(pos.x * 0.37 + pos.y) * 8.0) as usize;
    let mut sprite = sprites.sparks.sprite(frame(sparks::MUZZLE, variant));
    sprite.color = Color::srgba(1.0, 1.0, 1.0, 0.95);
    commands.spawn((
        RunScoped,
        Muzzle { life: MUZZLE_LIFE },
        sprite,
        Transform::from_xyz(pos.x, pos.y, 6.8).with_rotation(Quat::from_rotation_z(aim.to_angle())),
    ));
}

/// Plays `row` of `sheet` (a death row) on a body that is flung by `vel`,
/// lands on the terrain and blinks out. `half` is the body's physics box.
pub fn corpse(
    commands: &mut Commands,
    sheet: &Sheet,
    row: usize,
    pos: Vec2,
    half: Vec2,
    flip: bool,
    vel: Vec2,
) {
    let mut sprite = sheet.sprite(frame(row, 0));
    sprite.flip_x = flip;
    commands.spawn((
        RunScoped,
        Corpse {
            vel,
            half,
            life: CORPSE_LIFE,
        },
        sprite,
        Animation::once(frame(row, 0), 8, 10.0),
        Transform::from_xyz(pos.x, pos.y, 1.8),
    ));
}

/// The smoking remains of a destroyed turret.
pub fn wreck(commands: &mut Commands, sprites: &SpriteAssets, pos: Vec2) {
    commands.spawn((
        RunScoped,
        sprites.turret.sprite(frame(turret::WRECK, 0)),
        Animation::looping(frame(turret::WRECK, 0), 8, 8.0),
        Transform::from_xyz(pos.x, pos.y, 1.7),
    ));
}

fn update_fx(
    time: Res<Time>,
    mut commands: Commands,
    mut explosions: Query<(Entity, &mut Explosion), (Without<Spark>, Without<Muzzle>)>,
    mut sparks: Query<(Entity, &mut Spark, &mut Sprite, &mut Transform), Without<Explosion>>,
    mut muzzles: Query<(Entity, &mut Muzzle, &mut Sprite), (Without<Spark>, Without<Explosion>)>,
) {
    let dt = time.delta_secs();

    for (entity, mut explosion) in &mut explosions {
        explosion.life -= dt;
        if explosion.life <= 0.0 {
            commands.entity(entity).despawn();
        }
    }

    for (entity, mut spark, mut sprite, mut transform) in &mut sparks {
        spark.life -= dt;
        if spark.life <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        spark.vel.y -= spark.gravity * dt;
        transform.translation.x += spark.vel.x * dt;
        transform.translation.y += spark.vel.y * dt;
        let alpha = spark.life / spark.max_life;
        sprite.color.set_alpha(alpha);
    }

    for (entity, mut flash, mut sprite) in &mut muzzles {
        flash.life -= dt;
        if flash.life <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        sprite.color.set_alpha(flash.life / MUZZLE_LIFE);
    }
}

fn update_corpses(
    time: Res<Time>,
    mut commands: Commands,
    terrain: Res<Terrain>,
    mut corpses: Query<(Entity, &mut Corpse, &mut Transform, &mut Visibility)>,
) {
    let dt = time.delta_secs().min(0.05);
    for (entity, mut corpse, mut transform, mut visibility) in &mut corpses {
        corpse.life -= dt;
        let mut pos = transform.translation.truncate();
        if corpse.life <= 0.0 || pos.y < KILL_Y {
            commands.entity(entity).despawn();
            continue;
        }
        let mut vel = corpse.vel;
        vel.y = (vel.y - 1000.0 * dt).max(-900.0);
        if physics::move_body(&mut pos, &mut vel, corpse.half, &terrain.0, dt) {
            vel.x *= (1.0 - 10.0 * dt).max(0.0);
        }
        corpse.vel = vel;
        transform.translation.x = pos.x;
        transform.translation.y = pos.y;
        *visibility = if corpse.life < 0.45 && (corpse.life * 16.0) as i32 % 2 == 0 {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
    }
}
