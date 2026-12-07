//! Explosions, sparks and muzzle flashes.

use bevy::color::Alpha;
use bevy::prelude::*;

use crate::AppSystems;
use crate::art::SpriteAssets;
use crate::state::RunScoped;

#[derive(Component)]
struct Explosion {
    life: f32,
    max_life: f32,
    size: f32,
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

pub fn plugin(app: &mut App) {
    app.add_systems(Update, update_fx.in_set(AppSystems::Simulation));
}

fn hash(seed: f32) -> f32 {
    ((seed.sin() * 43_758.545).fract() * 2.0 - 1.0).abs()
}

/// A fireball plus a handful of sparks.
pub fn explosion(commands: &mut Commands, sprites: &SpriteAssets, pos: Vec2, size: f32) {
    commands.spawn((
        RunScoped,
        Explosion {
            life: 0.5,
            max_life: 0.5,
            size,
        },
        Sprite {
            image: sprites.fireball.clone(),
            custom_size: Some(Vec2::splat(size * 0.5)),
            color: Color::srgba(1.0, 0.9, 0.6, 1.0),
            ..default()
        },
        Transform::from_xyz(pos.x, pos.y, 6.0),
    ));
    for index in 0..8 {
        let angle = hash(pos.x + index as f32 * 3.7) * std::f32::consts::TAU;
        let speed = 70.0 + hash(pos.y + index as f32 * 7.1) * 220.0;
        let life = 0.25 + hash(pos.x + index as f32 * 1.3) * 0.35;
        let color = if index % 2 == 0 {
            Color::srgba(1.0, 0.72, 0.25, 1.0)
        } else {
            Color::srgba(1.0, 0.42, 0.12, 1.0)
        };
        commands.spawn((
            RunScoped,
            Spark {
                vel: Vec2::from_angle(angle) * speed,
                life,
                max_life: life,
                gravity: 260.0,
            },
            Sprite {
                image: sprites.particle.clone(),
                custom_size: Some(Vec2::splat(7.0)),
                color,
                ..default()
            },
            Transform::from_xyz(pos.x, pos.y, 6.5),
        ));
    }
}

/// Short bright flash at the muzzle.
pub fn muzzle(commands: &mut Commands, sprites: &SpriteAssets, pos: Vec2, aim: Vec2) {
    let pos = pos + aim * 8.0;
    commands.spawn((
        RunScoped,
        Muzzle { life: 0.06 },
        Sprite {
            image: sprites.particle.clone(),
            custom_size: Some(Vec2::splat(15.0)),
            color: Color::srgba(1.0, 0.95, 0.65, 0.95),
            ..default()
        },
        Transform::from_xyz(pos.x, pos.y, 6.8),
    ));
}

fn update_fx(
    time: Res<Time>,
    mut commands: Commands,
    mut explosions: Query<(Entity, &mut Explosion, &mut Sprite, &mut Transform), Without<Spark>>,
    mut sparks: Query<(Entity, &mut Spark, &mut Sprite, &mut Transform), Without<Explosion>>,
    mut muzzles: Query<(Entity, &mut Muzzle, &mut Sprite), (Without<Spark>, Without<Explosion>)>,
) {
    let dt = time.delta_secs();

    for (entity, mut explosion, mut sprite, mut transform) in &mut explosions {
        explosion.life -= dt;
        if explosion.life <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let progress = 1.0 - explosion.life / explosion.max_life;
        let scale = explosion.size * (0.55 + progress * 1.15);
        sprite.custom_size = Some(Vec2::splat(scale));
        sprite.color = Color::srgba(1.0, 0.88, 0.55, (1.0 - progress).powf(1.4));
        transform.translation.z = 6.0;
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
        sprite.color.set_alpha(flash.life / 0.06);
    }
}
