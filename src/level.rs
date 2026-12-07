//! Stage 1, "Sea Lion Beach": right-scrolling Falklands terrain, enemy
//! placements, weapon pods, and the layered jungle backdrop.

use bevy::prelude::*;
use bevy::sprite::{Anchor, SpriteImageMode};

use crate::AppSystems;
use crate::art::{Animation, SpriteAssets, TerrainArt};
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
        .add_systems(Update, scroll_backdrop.in_set(AppSystems::Presentation));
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

/// The sky and sea, fixed to the screen.
#[derive(Component)]
struct SkyBackdrop;

/// One tile of a horizontally repeating layer that scrolls at `factor` times
/// the camera speed (above 1.0 it is foreground, rushing past).
#[derive(Component)]
struct Parallax {
    factor: f32,
    width: f32,
    tile: f32,
}

/// Width of every repeating backdrop layer.
const LAYER_W: f32 = 1024.0;
/// River surface; the water is visible in the pits between cliffs.
const WATER_Y: f32 = -36.0;

// Pixel sizes of the textures in `assets/stage/terrain`.
const GRASS_H: f32 = 24.0;
/// Grass blades drawn above the walking surface.
const BLADES: f32 = 6.0;
const GRASS_CAP_W: f32 = 16.0;
const CLIFF_EDGE_W: f32 = 12.0;
const STONE_EDGE_W: f32 = 8.0;
const STEEL_TOP_H: f32 = 8.0;
const STEEL_EDGE_W: f32 = 4.0;
const LEDGE_H: f32 = 26.0;
const LEDGE_END_W: f32 = 10.0;
const BRIDGE_POST_W: f32 = 8.0;

/// Props in `props.png`, row-major.
const GROUND_PROPS: [usize; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
const ROCK_PROPS: [usize; 4] = [2, 4, 8, 9];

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
    // (image, height, scroll factor, bottom edge, z)
    for (image, height, factor, bottom, z) in [
        (sprites.far.clone(), 112.0, 0.1, 48.0, -18.0),
        (sprites.mid.clone(), 240.0, 0.3, -42.0, -16.0),
        (sprites.near.clone(), 300.0, 0.55, -56.0, -14.0),
        (sprites.foreground.clone(), 96.0, 1.35, -80.0, 8.0),
    ] {
        for tile in 0..2 {
            commands.spawn((
                Parallax {
                    factor,
                    width: LAYER_W,
                    tile: tile as f32,
                },
                Sprite {
                    image: image.clone(),
                    custom_size: Some(Vec2::new(LAYER_W, height)),
                    ..default()
                },
                Anchor::BOTTOM_CENTER,
                Transform::from_xyz(0.0, bottom, z),
            ));
        }
    }
    let mut water = sprites.water.sprite(0);
    water.custom_size = Some(Vec2::new(STAGE_END + VIEW_W, sprites.water.cell.y));
    water.image_mode = SpriteImageMode::Tiled {
        tile_x: true,
        tile_y: false,
        stretch_value: 1.0,
    };
    commands.spawn((
        water,
        Animation::looping(0, 8, 8.0),
        Anchor::TOP_LEFT,
        Transform::from_xyz(-VIEW_W / 2.0, WATER_Y, -10.0),
    ));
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

    let art = &sprites.terrain;
    let runs = ground_runs(&terrain.0);
    for run in &runs {
        solid(&mut commands, art, run, 0.0);
    }
    for block in &terrain.0 {
        match block.kind {
            BlockKind::Ground => {}
            // Rocks and crates stand on the ground, so they go behind it.
            BlockKind::Rock | BlockKind::Crate => solid(&mut commands, art, block, -0.6),
            BlockKind::Platform => {
                let over_ground =
                    ground_at(&terrain.0, (block.min.x + block.max.x) / 2.0).is_some();
                walkway(&mut commands, art, block, over_ground);
            }
        }
    }
    scatter_props(&mut commands, &sprites, &terrain.0, &runs);

    commands.insert_resource(PendingSpawns {
        enemies: SPAWNS.to_vec(),
        pods: PODS.to_vec(),
    });
}

/// Ground blocks that touch end to end, merged so the cliff texture and grass
/// run on without a seam.
fn ground_runs(terrain: &[Block]) -> Vec<Block> {
    let mut ground: Vec<Block> = terrain
        .iter()
        .filter(|block| block.kind == BlockKind::Ground)
        .copied()
        .collect();
    ground.sort_by(|a, b| a.min.x.partial_cmp(&b.min.x).unwrap());
    let mut runs: Vec<Block> = Vec::new();
    for block in ground {
        match runs.last_mut() {
            Some(last)
                if (last.max.x - block.min.x).abs() < 0.5
                    && last.max.y == block.max.y
                    && last.min.y == block.min.y =>
            {
                last.max.x = block.max.x;
            }
            _ => runs.push(block),
        }
    }
    runs
}

/// A texture repeated over `size`, starting from its top-left corner.
fn tiled(image: &Handle<Image>, size: Vec2, tile_x: bool, tile_y: bool) -> Sprite {
    Sprite {
        image: image.clone(),
        custom_size: Some(size),
        image_mode: SpriteImageMode::Tiled {
            tile_x,
            tile_y,
            stretch_value: 1.0,
        },
        ..default()
    }
}

/// Spawn a terrain piece with its top-left corner at `corner`.
fn piece(commands: &mut Commands, sprite: Sprite, corner: Vec2, z: f32) {
    commands.spawn((
        RunScoped,
        sprite,
        Anchor::TOP_LEFT,
        Transform::from_xyz(corner.x, corner.y, z),
    ));
}

/// Cliff, boulder pillar or steel bunker block, layered from `z` upwards.
fn solid(commands: &mut Commands, art: &TerrainArt, block: &Block, z: f32) {
    let size = block.max - block.min;
    let top_left = Vec2::new(block.min.x, block.max.y);
    let (body, left, right, edge) = match block.kind {
        BlockKind::Rock => (&art.stone, &art.stone_left, &art.stone_right, STONE_EDGE_W),
        BlockKind::Crate => (&art.steel, &art.steel_left, &art.steel_right, STEEL_EDGE_W),
        _ => (&art.cliff, &art.cliff_left, &art.cliff_right, CLIFF_EDGE_W),
    };
    piece(commands, tiled(body, size, true, true), top_left, z);
    piece(
        commands,
        tiled(left, Vec2::new(edge, size.y), false, true),
        top_left,
        z + 0.01,
    );
    piece(
        commands,
        tiled(right, Vec2::new(edge, size.y), false, true),
        Vec2::new(block.max.x - edge, block.max.y),
        z + 0.01,
    );
    if block.kind == BlockKind::Crate {
        piece(
            commands,
            tiled(&art.steel_top, Vec2::new(size.x, STEEL_TOP_H), true, false),
            top_left,
            z + 0.02,
        );
        return;
    }
    // Grass over the top, curling down at both ends.
    let grass_top = block.max.y + BLADES;
    piece(
        commands,
        tiled(
            &art.grass,
            Vec2::new(size.x - 2.0 * GRASS_CAP_W, GRASS_H),
            true,
            false,
        ),
        Vec2::new(block.min.x + GRASS_CAP_W, grass_top),
        z + 0.05,
    );
    for (image, x) in [
        (&art.grass_left, block.min.x),
        (&art.grass_right, block.max.x - GRASS_CAP_W),
    ] {
        piece(
            commands,
            tiled(image, Vec2::new(GRASS_CAP_W, GRASS_H), false, false),
            Vec2::new(x, grass_top),
            z + 0.05,
        );
    }
}

/// A one-way platform: a grassy ledge over solid ground, a girder bridge
/// over a pit.
fn walkway(commands: &mut Commands, art: &TerrainArt, block: &Block, over_ground: bool) {
    let width = block.max.x - block.min.x;
    let top = block.max.y + BLADES;
    let z = 0.3;
    if over_ground {
        piece(
            commands,
            tiled(
                &art.ledge,
                Vec2::new(width - 2.0 * LEDGE_END_W, LEDGE_H),
                true,
                false,
            ),
            Vec2::new(block.min.x + LEDGE_END_W, top),
            z,
        );
        for (image, x) in [
            (&art.ledge_left, block.min.x),
            (&art.ledge_right, block.max.x - LEDGE_END_W),
        ] {
            piece(
                commands,
                tiled(image, Vec2::new(LEDGE_END_W, LEDGE_H), false, false),
                Vec2::new(x, top),
                z,
            );
        }
    } else {
        piece(
            commands,
            tiled(&art.bridge, Vec2::new(width, LEDGE_H), true, false),
            Vec2::new(block.min.x, top),
            z,
        );
        for (x, flip) in [(block.min.x, false), (block.max.x, true)] {
            let mut post = tiled(
                &art.bridge_post,
                Vec2::new(BRIDGE_POST_W, LEDGE_H),
                false,
                false,
            );
            post.flip_x = flip;
            piece(
                commands,
                post,
                Vec2::new(x - BRIDGE_POST_W / 2.0, top),
                z + 0.01,
            );
        }
    }
}

/// Deterministic 0..1 hash used to scatter decoration without an RNG.
fn hash01(seed: f32) -> f32 {
    (seed.sin() * 43_758.545).fract().abs()
}

/// Bushes, ferns, sandbags and signs planted along the cliff tops (and a few
/// plants on the boulder pillars), tucked behind the grass blades.
fn scatter_props(
    commands: &mut Commands,
    sprites: &SpriteAssets,
    terrain: &[Block],
    runs: &[Block],
) {
    let plant = |commands: &mut Commands, index: usize, x: f32, top: f32, z: f32| {
        commands.spawn((
            RunScoped,
            sprites.props.sprite(index),
            Anchor::BOTTOM_CENTER,
            Transform::from_xyz(x, top - 2.0, z),
        ));
    };
    for run in runs {
        let mut x = run.min.x + 44.0;
        while x < run.max.x - 44.0 {
            let roll = hash01(x * 0.37);
            let covered = terrain.iter().any(|block| {
                matches!(block.kind, BlockKind::Rock | BlockKind::Crate)
                    && x > block.min.x - 28.0
                    && x < block.max.x + 28.0
            });
            if !covered && roll > 0.3 {
                let pick = (hash01(x * 1.71) * GROUND_PROPS.len() as f32) as usize;
                plant(
                    commands,
                    GROUND_PROPS[pick % GROUND_PROPS.len()],
                    x,
                    run.max.y,
                    0.03,
                );
            }
            x += 70.0 + roll * 150.0;
        }
    }
    for block in terrain.iter().filter(|block| block.kind == BlockKind::Rock) {
        let width = block.max.x - block.min.x;
        let count = (width / 120.0).floor().max(1.0) as usize;
        for k in 0..count {
            let x = block.min.x + width * (k as f32 + 0.5) / count as f32;
            let pick = (hash01(x * 2.3) * ROCK_PROPS.len() as f32) as usize;
            plant(
                commands,
                ROCK_PROPS[pick % ROCK_PROPS.len()],
                x,
                block.max.y,
                -0.57,
            );
        }
    }
}

fn scroll_backdrop(
    camera: Res<GameCamera>,
    mut sky: Query<&mut Transform, (With<SkyBackdrop>, Without<Parallax>)>,
    mut layers: Query<(&Parallax, &mut Transform), Without<SkyBackdrop>>,
) {
    for mut transform in &mut sky {
        transform.translation.x = camera.x;
        transform.translation.y = CAMERA_Y;
    }
    let left = camera.x - VIEW_W / 2.0;
    for (layer, mut transform) in &mut layers {
        let offset = (camera.x * layer.factor).rem_euclid(layer.width);
        transform.translation.x = left - offset + layer.width * (layer.tile + 0.5);
    }
}
