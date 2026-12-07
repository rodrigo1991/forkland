//! Bullets, pods, dropped weapon icons and everything that hurts something.

use bevy::prelude::*;

use crate::AppSystems;
use crate::art::{Animation, SpriteAssets, frame, sniper, soldier};
use crate::audio::SoundEffect;
use crate::boss::Boss;
use crate::camera::GameCamera;
use crate::enemies::{Enemy, EnemyKind, EnemyShot, Pod, TurretBarrel};
use crate::fx;
use crate::input::Rumble;
use crate::level::{self, KILL_Y, Terrain};
use crate::physics::overlaps;
use crate::player::{Player, PlayerHit};
use crate::state::RunScoped;
use crate::weapons::{Shot, Weapon};

#[derive(Component)]
pub struct Icon {
    pub weapon: Weapon,
    pub vel: Vec2,
    pub landed: bool,
    pub base_y: f32,
}

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (
            move_shots,
            shots_hit,
            enemy_shots_hit,
            contact_damage,
            update_pods,
            update_icons,
        )
            .in_set(AppSystems::Simulation),
    );
}

fn move_shots(
    time: Res<Time>,
    mut commands: Commands,
    camera: Res<GameCamera>,
    enemies: Query<(&Transform, &Enemy), (Without<Shot>, Without<Boss>)>,
    bosses: Query<&Transform, (With<Boss>, Without<Shot>, Without<Enemy>)>,
    mut shots: Query<
        (Entity, &mut Shot, &mut Transform),
        (With<Shot>, Without<Enemy>, Without<Boss>),
    >,
) {
    let dt = time.delta_secs().min(0.05);
    for (entity, mut shot, mut transform) in &mut shots {
        let pos = transform.translation.truncate();
        if shot.homing {
            let mut best: Option<(f32, Vec2)> = None;
            for (enemy_transform, _) in &enemies {
                let target = enemy_transform.translation.truncate();
                let distance = target.distance_squared(pos);
                if distance < 620.0 * 620.0 && best.is_none_or(|(best, _)| distance < best) {
                    best = Some((distance, target));
                }
            }
            for boss_transform in &bosses {
                let target = boss_transform.translation.truncate();
                let distance = target.distance_squared(pos);
                if distance < 620.0 * 620.0 && best.is_none_or(|(best, _)| distance < best) {
                    best = Some((distance, target));
                }
            }
            if let Some((_, target)) = best {
                let speed = shot.vel.length();
                let desired = (target - pos).normalize_or_zero() * speed;
                shot.vel = shot.vel.lerp(desired, (6.0 * dt).min(1.0));
            }
        }
        transform.translation.x += shot.vel.x * dt;
        transform.translation.y += shot.vel.y * dt;
        transform.rotation = Quat::from_rotation_z(shot.vel.to_angle());
        shot.life -= dt;
        let pos = transform.translation;
        if shot.life <= 0.0
            || pos.x < camera.left() - 90.0
            || pos.x > camera.right() + 90.0
            || pos.y < -110.0
            || pos.y > 430.0
        {
            commands.entity(entity).despawn();
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn shots_hit(
    mut commands: Commands,
    sprites: Res<SpriteAssets>,
    mut sounds: MessageWriter<SoundEffect>,
    mut rumbles: MessageWriter<Rumble>,
    mut camera: ResMut<GameCamera>,
    mut shots: Query<(Entity, &mut Shot, &Transform)>,
    mut enemies: Query<(Entity, &mut Enemy, &Transform), Without<Boss>>,
    mut bosses: Query<(Entity, &mut Boss, &Transform), Without<Enemy>>,
    pods: Query<(Entity, &Pod, &Transform)>,
    barrels: Query<(Entity, &TurretBarrel)>,
) {
    for (shot_entity, mut shot, shot_transform) in &mut shots {
        let pos = shot_transform.translation.truncate();
        let mut consumed = false;

        for (enemy_entity, mut enemy, enemy_transform) in &mut enemies {
            // Already killed by another shot this frame (despawn is deferred).
            if enemy.hp <= 0 || shot.hits.contains(&enemy_entity) {
                continue;
            }
            let enemy_pos = enemy_transform.translation.truncate();
            if !overlaps(pos, Vec2::new(5.0, 4.0), enemy_pos, enemy.kind.half()) {
                continue;
            }
            enemy.hp -= shot.damage;
            shot.hits.push(enemy_entity);
            if enemy.hp > 0 {
                fx::explosion(&mut commands, &sprites, pos, 12.0);
                consumed = !shot.pierce;
                break;
            }
            match enemy.kind {
                EnemyKind::Runner | EnemyKind::Sniper => {
                    // Infantry get blown off their feet, Contra style.
                    let (sheet, row) = if enemy.kind == EnemyKind::Runner {
                        (&sprites.soldier, soldier::DEATH)
                    } else {
                        (&sprites.sniper, sniper::DEATH)
                    };
                    let away = if shot.vel.x >= 0.0 { 1.0 } else { -1.0 };
                    fx::explosion(&mut commands, &sprites, pos, 16.0);
                    fx::corpse(
                        &mut commands,
                        sheet,
                        row,
                        enemy_pos,
                        enemy.kind.half(),
                        away > 0.0,
                        Vec2::new(away * 80.0, 240.0),
                    );
                }
                EnemyKind::Turret => {
                    fx::explosion(&mut commands, &sprites, enemy_pos, 44.0);
                    fx::wreck(&mut commands, &sprites, enemy_pos);
                }
                EnemyKind::Dog | EnemyKind::Drone => {
                    fx::explosion(&mut commands, &sprites, enemy_pos, 38.0);
                }
            }
            camera.shake(2.5);
            sounds.write(SoundEffect::Boom);
            rumbles.write(Rumble::new(shot.owner, 0.25, 0.4, 90));
            for (barrel_entity, barrel) in &barrels {
                if barrel.owner == enemy_entity {
                    commands.entity(barrel_entity).despawn();
                }
            }
            commands.entity(enemy_entity).despawn();
            consumed = !shot.pierce;
            break;
        }

        if !consumed {
            for (boss_entity, mut boss, boss_transform) in &mut bosses {
                if boss.dead || shot.hits.contains(&boss_entity) {
                    continue;
                }
                let boss_pos = boss_transform.translation.truncate();
                if !overlaps(pos, Vec2::new(5.0, 4.0), boss_pos, Vec2::new(64.0, 28.0)) {
                    continue;
                }
                boss.hp -= shot.damage;
                boss.flash = 0.08;
                shot.hits.push(boss_entity);
                fx::explosion(&mut commands, &sprites, pos, 10.0);
                sounds.write(SoundEffect::Hit);
                rumbles.write(Rumble::new(shot.owner, 0.2, 0.3, 45));
                if boss.hp <= 0 && !boss.dead {
                    boss.hp = 0;
                    boss.dead = true;
                    boss.death_timer = 2.2;
                    camera.shake(8.0);
                }
                consumed = !shot.pierce;
                break;
            }
        }

        if !consumed {
            for (pod_entity, pod, pod_transform) in &pods {
                let pod_pos = pod_transform.translation.truncate();
                if !overlaps(pos, Vec2::new(5.0, 4.0), pod_pos, Vec2::splat(12.0)) {
                    continue;
                }
                fx::explosion(&mut commands, &sprites, pod_pos, 26.0);
                sounds.write(SoundEffect::Hit);
                commands.entity(pod_entity).despawn();
                let row = pod.weapon.pod_index();
                commands.spawn((
                    RunScoped,
                    Icon {
                        weapon: pod.weapon,
                        vel: Vec2::ZERO,
                        landed: false,
                        base_y: pod_pos.y,
                    },
                    sprites.pickup.sprite(frame(row, 0)),
                    Animation::looping(frame(row, 0), 8, 10.0),
                    Transform::from_xyz(pod_pos.x, pod_pos.y, 2.6),
                ));
                consumed = true;
                break;
            }
        }

        if consumed {
            commands.entity(shot_entity).despawn();
        }
    }
}

fn enemy_shots_hit(
    time: Res<Time>,
    mut commands: Commands,
    camera: Res<GameCamera>,
    mut hits: MessageWriter<PlayerHit>,
    mut shots: Query<(Entity, &mut EnemyShot, &mut Transform), Without<Player>>,
    players: Query<(Entity, &Player, &Transform), Without<EnemyShot>>,
) {
    let dt = time.delta_secs().min(0.05);
    for (shot_entity, mut shot, mut transform) in &mut shots {
        shot.vel.y -= shot.gravity * dt;
        transform.translation.x += shot.vel.x * dt;
        transform.translation.y += shot.vel.y * dt;
        transform.rotation = Quat::from_rotation_z(shot.vel.to_angle());
        let pos = transform.translation.truncate();
        if pos.x < camera.left() - 90.0
            || pos.x > camera.right() + 90.0
            || pos.y < -110.0
            || pos.y > 430.0
        {
            commands.entity(shot_entity).despawn();
            continue;
        }
        for (player_entity, player, player_transform) in &players {
            if player.dead || player.lives == 0 || player.invuln > 0.0 {
                continue;
            }
            if overlaps(
                pos,
                Vec2::splat(4.0),
                player_transform.translation.truncate(),
                Vec2::new(10.0, 18.0),
            ) {
                hits.write(PlayerHit {
                    entity: player_entity,
                    force: false,
                });
                commands.entity(shot_entity).despawn();
                break;
            }
        }
    }
}

fn contact_damage(
    mut hits: MessageWriter<PlayerHit>,
    enemies: Query<(&Enemy, &Transform)>,
    bosses: Query<&Transform, (With<Boss>, Without<Enemy>)>,
    players: Query<(Entity, &Player, &Transform), Without<Enemy>>,
) {
    for (player_entity, player, player_transform) in &players {
        if player.dead || player.lives == 0 || player.invuln > 0.0 {
            continue;
        }
        let pos = player_transform.translation.truncate();
        let body = Vec2::new(10.0, 18.0);
        let mut touched = false;
        for (enemy, enemy_transform) in &enemies {
            if overlaps(
                pos,
                body,
                enemy_transform.translation.truncate(),
                enemy.kind.half(),
            ) {
                touched = true;
                break;
            }
        }
        if !touched {
            for boss_transform in &bosses {
                if overlaps(
                    pos,
                    body,
                    boss_transform.translation.truncate(),
                    Vec2::new(64.0, 28.0),
                ) {
                    touched = true;
                    break;
                }
            }
        }
        if touched {
            hits.write(PlayerHit {
                entity: player_entity,
                force: false,
            });
        }
    }
}

fn update_pods(
    time: Res<Time>,
    mut commands: Commands,
    camera: Res<GameCamera>,
    mut pods: Query<(Entity, &Pod, &mut Transform)>,
) {
    let dt = time.delta_secs();
    for (entity, _, mut transform) in &mut pods {
        transform.translation.x -= 92.0 * dt;
        if transform.translation.x < camera.left() - 80.0 {
            commands.entity(entity).despawn();
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn update_icons(
    time: Res<Time>,
    mut commands: Commands,
    terrain: Res<Terrain>,
    mut sounds: MessageWriter<SoundEffect>,
    mut rumbles: MessageWriter<Rumble>,
    mut icons: Query<(Entity, &mut Icon, &mut Transform), Without<Player>>,
    mut players: Query<(&mut Player, &Transform), Without<Icon>>,
) {
    let dt = time.delta_secs();
    for (entity, mut icon, mut transform) in &mut icons {
        if !icon.landed {
            icon.vel.y = (icon.vel.y - 900.0 * dt).max(-700.0);
            transform.translation.y += icon.vel.y * dt;
            if transform.translation.y < KILL_Y {
                commands.entity(entity).despawn();
                continue;
            }
            if let Some(top) = level::ground_at(&terrain.0, transform.translation.x) {
                if transform.translation.y <= top + 14.0 {
                    transform.translation.y = top + 14.0;
                    icon.landed = true;
                    icon.base_y = transform.translation.y;
                }
            }
        } else {
            transform.translation.y = icon.base_y + (time.elapsed_secs() * 4.0).sin() * 3.0;
        }

        let pos = transform.translation.truncate();
        for (mut player, player_transform) in &mut players {
            if player.dead || player.lives == 0 {
                continue;
            }
            if overlaps(
                pos,
                Vec2::splat(13.0),
                player_transform.translation.truncate(),
                Vec2::new(12.0, 20.0),
            ) {
                player.weapon = icon.weapon;
                player.cooldown = 0.0;
                sounds.write(SoundEffect::Power);
                rumbles.write(Rumble::new(player.index, 0.5, 0.5, 220));
                commands.entity(entity).despawn();
                break;
            }
        }
    }
}
