//! Stage 1, "Sea Lion Beach": right-scrolling Falklands terrain, enemy
//! placements, weapon pods, and the backdrop.

use bevy::prelude::*;
use bevy::sprite::Anchor;

use crate::AppSystems;
use crate::art::SpriteAssets;
use crate::camera::GameCamera;
use crate::enemies::EnemyKind;
use crate::state::{GamePhase, RunScoped, Session};
use crate::weapons::Weapon;

pub const VIEW_W: f32 = 640.0;
pub const VIEW_H: f32 = 360.0;
pub const CAMERA_Y: f32 = 100.0;
pub const STAGE_END: f32 = 7680.0;
pub const KILL_Y: f32 = -130.0;
pub const BOSS_TRIGGER: f32 = 7020.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BlockKind {
    Ground,
    Rock,
    Crate,
    Platform,
}

#[derive(Clone, Copy)]
pub struct Block {
    pub min: Vec2,
    pub max: Vec2,
    pub kind: BlockKind,
}

impl Block {
    pub fn is_solid(&self) -> bool {
        !matches!(self.kind, BlockKind::Platform)
    }
}

#[derive(Resource)]
pub struct Terrain(pub Vec<Block>);

/// One enemy placed in the stage. `y` is the surface it stands on (or its
/// hover height for drones).
#[derive(Clone, Copy)]
pub struct SpawnDef {
    pub kind: EnemyKind,
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy)]
pub struct PodDef {
    pub trigger: f32,
    pub weapon: Weapon,
}

#[derive(Resource)]
pub struct PendingSpawns {
    pub enemies: Vec<SpawnDef>,
    pub pods: Vec<PodDef>,
}

pub fn plugin(app: &mut App) {
    app.insert_resource(Terrain(terrain()))
        .add_systems(Startup, spawn_backdrop)
        .add_systems(OnEnter(GamePhase::Playing), spawn_stage)
        .add_systems(
            Update,
            (follow_backdrop, parallax_hills).in_set(AppSystems::Presentation),
        );
}

fn ground(x0: f32, x1: f32) -> Block {
    Block {
        min: Vec2::new(x0, -120.0),
        max: Vec2::new(x1, 0.0),
        kind: BlockKind::Ground,
    }
}

fn rock(x: f32, w: f32, top: f32) -> Block {
    Block {
        min: Vec2::new(x, -60.0),
        max: Vec2::new(x + w, top),
        kind: BlockKind::Rock,
    }
}

fn crate_(x: f32, w: f32, top: f32) -> Block {
    Block {
        min: Vec2::new(x, -60.0),
        max: Vec2::new(x + w, top),
        kind: BlockKind::Crate,
    }
}

fn platform(x: f32, w: f32, top: f32) -> Block {
    Block {
        min: Vec2::new(x, top - 10.0),
        max: Vec2::new(x + w, top),
        kind: BlockKind::Platform,
    }
}

fn terrain() -> Vec<Block> {
    vec![
        // Beach landing.
        ground(0.0, 620.0),
        ground(730.0, 1380.0),
        ground(1490.0, 2060.0),
        ground(2170.0, 2860.0),
        ground(2970.0, 3660.0),
        ground(3770.0, 4440.0),
        ground(4550.0, 5400.0),
        ground(5510.0, 6160.0),
        ground(6270.0, 6900.0),
        // Boss arena.
        ground(6900.0, 7680.0),
        // First ridge: two rock steps and a wooden walkway.
        rock(900.0, 60.0, 60.0),
        rock(1060.0, 80.0, 100.0),
        platform(1200.0, 130.0, 90.0),
        // Plateau with overhead walkways.
        platform(1580.0, 90.0, 90.0),
        platform(1800.0, 150.0, 150.0),
        // Turret canyon.
        crate_(2260.0, 40.0, 40.0),
        crate_(2680.0, 40.0, 40.0),
        // Broken bridge.
        platform(2890.0, 70.0, 60.0),
        // Bunker line.
        crate_(3380.0, 50.0, 60.0),
        platform(3700.0, 60.0, 70.0),
        crate_(3840.0, 60.0, 60.0),
        crate_(3960.0, 60.0, 100.0),
        platform(4200.0, 120.0, 70.0),
        // Hill ascent to the plateau.
        rock(4560.0, 90.0, 60.0),
        rock(4690.0, 90.0, 120.0),
        rock(4820.0, 90.0, 180.0),
        rock(4920.0, 480.0, 190.0),
        platform(5410.0, 90.0, 100.0),
        // Descent and final approach.
        crate_(5800.0, 50.0, 50.0),
        platform(5900.0, 110.0, 100.0),
        platform(6300.0, 120.0, 70.0),
        platform(6700.0, 120.0, 80.0),
    ]
}

/// The highest solid surface at `x`, if any.
pub fn ground_at(terrain: &[Block], x: f32) -> Option<f32> {
    terrain
        .iter()
        .filter(|block| block.is_solid() && x >= block.min.x && x <= block.max.x)
        .map(|block| block.max.y)
        .filter(|top| *top > KILL_Y)
        .max_by(|a, b| a.partial_cmp(b).unwrap())
}

/// A safe spot near `near_x` to drop a respawning player.
pub fn respawn_point(terrain: &[Block], near_x: f32) -> Vec2 {
    for offset in (0..=420).step_by(20) {
        for sign in [1.0, -1.0] {
            let x = (near_x + offset as f32 * sign).clamp(20.0, STAGE_END - 20.0);
            if let Some(top) = ground_at(terrain, x) {
                return Vec2::new(x, top + 22.0);
            }
        }
    }
    Vec2::new(near_x, 40.0)
}

/// [enemy spawns] — y is the surface top (drones use it as hover height).
pub const SPAWNS: &[SpawnDef] = &[
    SpawnDef {
        kind: EnemyKind::Runner,
        x: 380.0,
        y: 0.0,
    },
    SpawnDef {
        kind: EnemyKind::Runner,
        x: 540.0,
        y: 0.0,
    },
    SpawnDef {
        kind: EnemyKind::Runner,
        x: 820.0,
        y: 0.0,
    },
    SpawnDef {
        kind: EnemyKind::Sniper,
        x: 930.0,
        y: 60.0,
    },
    SpawnDef {
        kind: EnemyKind::Runner,
        x: 1020.0,
        y: 0.0,
    },
    SpawnDef {
        kind: EnemyKind::Sniper,
        x: 1100.0,
        y: 100.0,
    },
    SpawnDef {
        kind: EnemyKind::Drone,
        x: 1250.0,
        y: 175.0,
    },
    SpawnDef {
        kind: EnemyKind::Runner,
        x: 1300.0,
        y: 0.0,
    },
    SpawnDef {
        kind: EnemyKind::Runner,
        x: 1600.0,
        y: 0.0,
    },
    SpawnDef {
        kind: EnemyKind::Sniper,
        x: 1660.0,
        y: 90.0,
    },
    SpawnDef {
        kind: EnemyKind::Drone,
        x: 1720.0,
        y: 190.0,
    },
    SpawnDef {
        kind: EnemyKind::Runner,
        x: 1860.0,
        y: 0.0,
    },
    SpawnDef {
        kind: EnemyKind::Sniper,
        x: 1870.0,
        y: 150.0,
    },
    SpawnDef {
        kind: EnemyKind::Runner,
        x: 1980.0,
        y: 0.0,
    },
    SpawnDef {
        kind: EnemyKind::Runner,
        x: 2230.0,
        y: 0.0,
    },
    SpawnDef {
        kind: EnemyKind::Turret,
        x: 2280.0,
        y: 40.0,
    },
    SpawnDef {
        kind: EnemyKind::Dog,
        x: 2400.0,
        y: 0.0,
    },
    SpawnDef {
        kind: EnemyKind::Dog,
        x: 2470.0,
        y: 0.0,
    },
    SpawnDef {
        kind: EnemyKind::Runner,
        x: 2550.0,
        y: 0.0,
    },
    SpawnDef {
        kind: EnemyKind::Turret,
        x: 2700.0,
        y: 40.0,
    },
    SpawnDef {
        kind: EnemyKind::Runner,
        x: 2820.0,
        y: 0.0,
    },
    SpawnDef {
        kind: EnemyKind::Runner,
        x: 3050.0,
        y: 0.0,
    },
    SpawnDef {
        kind: EnemyKind::Drone,
        x: 3100.0,
        y: 165.0,
    },
    SpawnDef {
        kind: EnemyKind::Sniper,
        x: 3200.0,
        y: 0.0,
    },
    SpawnDef {
        kind: EnemyKind::Turret,
        x: 3405.0,
        y: 60.0,
    },
    SpawnDef {
        kind: EnemyKind::Runner,
        x: 3500.0,
        y: 0.0,
    },
    SpawnDef {
        kind: EnemyKind::Dog,
        x: 3580.0,
        y: 0.0,
    },
    SpawnDef {
        kind: EnemyKind::Runner,
        x: 3920.0,
        y: 0.0,
    },
    SpawnDef {
        kind: EnemyKind::Turret,
        x: 3870.0,
        y: 60.0,
    },
    SpawnDef {
        kind: EnemyKind::Sniper,
        x: 3990.0,
        y: 100.0,
    },
    SpawnDef {
        kind: EnemyKind::Runner,
        x: 4100.0,
        y: 0.0,
    },
    SpawnDef {
        kind: EnemyKind::Drone,
        x: 4250.0,
        y: 200.0,
    },
    SpawnDef {
        kind: EnemyKind::Runner,
        x: 4300.0,
        y: 0.0,
    },
    SpawnDef {
        kind: EnemyKind::Dog,
        x: 4380.0,
        y: 0.0,
    },
    SpawnDef {
        kind: EnemyKind::Runner,
        x: 4600.0,
        y: 60.0,
    },
    SpawnDef {
        kind: EnemyKind::Sniper,
        x: 4700.0,
        y: 120.0,
    },
    SpawnDef {
        kind: EnemyKind::Runner,
        x: 4770.0,
        y: 120.0,
    },
    SpawnDef {
        kind: EnemyKind::Drone,
        x: 4850.0,
        y: 200.0,
    },
    SpawnDef {
        kind: EnemyKind::Sniper,
        x: 5000.0,
        y: 190.0,
    },
    SpawnDef {
        kind: EnemyKind::Runner,
        x: 5050.0,
        y: 190.0,
    },
    SpawnDef {
        kind: EnemyKind::Runner,
        x: 5200.0,
        y: 190.0,
    },
    SpawnDef {
        kind: EnemyKind::Drone,
        x: 5300.0,
        y: 225.0,
    },
    SpawnDef {
        kind: EnemyKind::Runner,
        x: 5380.0,
        y: 190.0,
    },
    SpawnDef {
        kind: EnemyKind::Runner,
        x: 5600.0,
        y: 0.0,
    },
    SpawnDef {
        kind: EnemyKind::Dog,
        x: 5650.0,
        y: 0.0,
    },
    SpawnDef {
        kind: EnemyKind::Dog,
        x: 5730.0,
        y: 0.0,
    },
    SpawnDef {
        kind: EnemyKind::Turret,
        x: 5820.0,
        y: 50.0,
    },
    SpawnDef {
        kind: EnemyKind::Runner,
        x: 5950.0,
        y: 0.0,
    },
    SpawnDef {
        kind: EnemyKind::Runner,
        x: 6320.0,
        y: 0.0,
    },
    SpawnDef {
        kind: EnemyKind::Sniper,
        x: 6350.0,
        y: 70.0,
    },
    SpawnDef {
        kind: EnemyKind::Runner,
        x: 6420.0,
        y: 0.0,
    },
    SpawnDef {
        kind: EnemyKind::Drone,
        x: 6480.0,
        y: 170.0,
    },
    SpawnDef {
        kind: EnemyKind::Runner,
        x: 6650.0,
        y: 0.0,
    },
    SpawnDef {
        kind: EnemyKind::Sniper,
        x: 6740.0,
        y: 80.0,
    },
    SpawnDef {
        kind: EnemyKind::Runner,
        x: 6850.0,
        y: 0.0,
    },
    SpawnDef {
        kind: EnemyKind::Turret,
        x: 6880.0,
        y: 0.0,
    },
];

pub const PODS: &[PodDef] = &[
    PodDef {
        trigger: 420.0,
        weapon: Weapon::Machine,
    },
    PodDef {
        trigger: 1500.0,
        weapon: Weapon::Spread,
    },
    PodDef {
        trigger: 3100.0,
        weapon: Weapon::Laser,
    },
    PodDef {
        trigger: 4600.0,
        weapon: Weapon::Missile,
    },
    PodDef {
        trigger: 6500.0,
        weapon: Weapon::Spread,
    },
];

#[derive(Component)]
struct SkyBackdrop;

#[derive(Component)]
struct Parallax {
    factor: f32,
    tile: f32,
}

fn spawn_backdrop(mut commands: Commands, sprites: Res<SpriteAssets>) {
    commands.spawn((
        SkyBackdrop,
        Sprite {
            image: sprites.sky.clone(),
            custom_size: Some(Vec2::new(VIEW_W, VIEW_H)),
            ..default()
        },
        Transform::from_xyz(VIEW_W / 2.0, CAMERA_Y, -20.0),
    ));
    for (image, factor, bottom, z) in [
        (sprites.far_hills.clone(), 0.3, -20.0, -18.0),
        (sprites.near_hills.clone(), 0.55, -40.0, -17.0),
    ] {
        for tile in 0..2 {
            commands.spawn((
                Parallax {
                    factor,
                    tile: tile as f32,
                },
                Sprite {
                    image: image.clone(),
                    custom_size: Some(Vec2::new(960.0, 200.0)),
                    ..default()
                },
                Anchor::BOTTOM_CENTER,
                Transform::from_xyz(tile as f32 * 960.0, bottom, z),
            ));
        }
    }
}

fn spawn_stage(
    mut commands: Commands,
    sprites: Res<SpriteAssets>,
    terrain: Res<Terrain>,
    mut camera: ResMut<GameCamera>,
    mut session: ResMut<Session>,
) {
    *camera = GameCamera::default();
    session.intro = 2.6;

    let colors = |kind: BlockKind| match kind {
        BlockKind::Ground => (Color::srgb(0.28, 0.38, 0.20), Color::srgb(0.42, 0.54, 0.28)),
        BlockKind::Rock => (Color::srgb(0.30, 0.32, 0.32), Color::srgb(0.44, 0.46, 0.45)),
        BlockKind::Crate => (Color::srgb(0.34, 0.23, 0.14), Color::srgb(0.48, 0.33, 0.20)),
        BlockKind::Platform => (Color::srgb(0.36, 0.26, 0.16), Color::srgb(0.54, 0.40, 0.24)),
    };
    for block in &terrain.0 {
        let size = block.max - block.min;
        let center = (block.min + block.max) / 2.0;
        let (body, top) = colors(block.kind);
        commands.spawn((
            RunScoped,
            Sprite {
                image: sprites.white.clone(),
                color: body,
                custom_size: Some(size),
                ..default()
            },
            Transform::from_xyz(center.x, center.y, 0.0),
        ));
        commands.spawn((
            RunScoped,
            Sprite {
                image: sprites.white.clone(),
                color: top,
                custom_size: Some(Vec2::new(size.x, 5.0)),
                ..default()
            },
            Transform::from_xyz(center.x, block.max.y - 2.5, 0.1),
        ));
        decorate_block(&mut commands, &sprites, block);
    }

    commands.insert_resource(PendingSpawns {
        enemies: SPAWNS.to_vec(),
        pods: PODS.to_vec(),
    });
}

/// Deterministic 0..1 hash used to scatter surface detail without a RNG.
fn hash01(seed: f32) -> f32 {
    (seed.sin() * 43_758.545).fract().abs()
}

/// Paint grass, stone speckles, crate planks and platform seams on top of the
/// flat block body so the terrain reads as ground instead of coloured boxes.
fn decorate_block(commands: &mut Commands, sprites: &SpriteAssets, block: &Block) {
    let size = block.max - block.min;
    let sprite = |color: Color, size: Vec2, x: f32, y: f32, z: f32| {
        (
            RunScoped,
            Sprite {
                image: sprites.white.clone(),
                color,
                custom_size: Some(size),
                ..default()
            },
            Transform::from_xyz(x, y, z),
        )
    };
    match block.kind {
        BlockKind::Ground => {
            let dark = Color::srgb(0.20, 0.29, 0.14);
            let light = Color::srgb(0.50, 0.63, 0.34);
            // Darker soil below the grass line so the ground has some depth.
            commands.spawn(sprite(
                Color::srgb(0.22, 0.30, 0.15),
                Vec2::new(size.x, (size.y - 26.0).max(0.0)),
                block.min.x + size.x / 2.0,
                block.min.y + (size.y - 26.0) / 2.0,
                0.02,
            ));
            let mut x = block.min.x + 5.0;
            let mut index = 0;
            while x < block.max.x - 6.0 {
                let height = 4.0 + (index % 3) as f32 * 1.5;
                commands.spawn(sprite(
                    dark,
                    Vec2::new(2.0, height),
                    x,
                    block.max.y + height / 2.0,
                    0.2,
                ));
                if index % 2 == 0 {
                    commands.spawn(sprite(
                        light,
                        Vec2::new(1.0, height - 1.0),
                        x + 3.0,
                        block.max.y + (height - 1.0) / 2.0,
                        0.2,
                    ));
                }
                if index % 3 == 1 {
                    let speck_x = x + 9.0;
                    let speck_y = block.max.y - 14.0 - (index * 13 % 44) as f32;
                    commands.spawn(sprite(dark, Vec2::new(4.0, 3.0), speck_x, speck_y, 0.05));
                }
                x += 28.0;
                index += 1;
            }
        }
        BlockKind::Rock => {
            let dark = Color::srgb(0.23, 0.25, 0.25);
            let light = Color::srgb(0.50, 0.52, 0.51);
            commands.spawn(sprite(
                light,
                Vec2::new(size.x - 10.0, 3.0),
                block.min.x + size.x / 2.0,
                block.max.y - 8.0,
                0.15,
            ));
            for index in 0..5 {
                let fx = hash01(block.min.x * 0.017 + index as f32 * 0.61);
                let fy = hash01(block.min.x * 0.031 + index as f32 * 0.43 + 1.7);
                let sx = block.min.x + 6.0 + fx * (size.x - 12.0);
                let sy = block.min.y + 10.0 + fy * (size.y - 22.0);
                let tone = if index % 2 == 0 { dark } else { light };
                commands.spawn(sprite(tone, Vec2::new(4.0 + fx * 6.0, 3.0), sx, sy, 0.15));
            }
        }
        BlockKind::Crate => {
            let dark = Color::srgb(0.24, 0.15, 0.09);
            let light = Color::srgb(0.55, 0.39, 0.24);
            for fraction in [0.34, 0.67] {
                commands.spawn(sprite(
                    dark,
                    Vec2::new(size.x, 2.0),
                    block.min.x + size.x / 2.0,
                    block.min.y + size.y * fraction,
                    0.15,
                ));
            }
            commands.spawn(sprite(
                light,
                Vec2::new(2.0, size.y - 8.0),
                block.min.x + 6.0,
                block.min.y + size.y / 2.0,
                0.15,
            ));
            commands.spawn(sprite(
                dark,
                Vec2::new(2.0, size.y - 8.0),
                block.max.x - 6.0,
                block.min.y + size.y / 2.0,
                0.15,
            ));
        }
        BlockKind::Platform => {
            let dark = Color::srgb(0.24, 0.16, 0.09);
            commands.spawn(sprite(
                dark,
                Vec2::new(size.x, 2.0),
                block.min.x + size.x / 2.0,
                block.min.y + 1.0,
                0.15,
            ));
            let mut x = block.min.x + 18.0;
            while x < block.max.x - 6.0 {
                commands.spawn(sprite(
                    dark,
                    Vec2::new(2.0, 5.0),
                    x,
                    block.max.y - 5.0,
                    0.15,
                ));
                x += 30.0;
            }
        }
    }
}

fn follow_backdrop(camera: Res<GameCamera>, mut sky: Query<&mut Transform, With<SkyBackdrop>>) {
    for mut transform in &mut sky {
        transform.translation.x = camera.x;
        transform.translation.y = CAMERA_Y;
    }
}

fn parallax_hills(camera: Res<GameCamera>, mut hills: Query<(&Parallax, &mut Transform)>) {
    for (parallax, mut transform) in &mut hills {
        let span = 960.0;
        let scrolled = camera.x * parallax.factor;
        let base = (scrolled / span).floor() * span;
        transform.translation.x = base + parallax.tile * span;
    }
}
