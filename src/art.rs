//! Sprite sheets, stage layers and terrain textures, embedded from `assets/`
//! (regenerate them with `python3 tools/artgen`).
//!
//! Every animated sheet is a grid of equally sized cells, eight frames per
//! row. Sprites are drawn 1:1, one texel per world unit, and each cell is
//! centred on its entity's physics centre.

use bevy::asset::RenderAssetUsages;
use bevy::image::{Image, ImageSampler};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::AppSystems;
use crate::state::Pause;

/// Frames per row on every sheet.
pub const FRAMES: usize = 8;

pub fn plugin(app: &mut App) {
    app.init_resource::<SpriteAssets>().add_systems(
        Update,
        animate
            .in_set(AppSystems::Presentation)
            .run_if(not(in_state(Pause::Paused))),
    );
}

/// Row-major index of `column` (wrapping) on `row` of an eight-wide sheet.
pub fn frame(row: usize, column: usize) -> usize {
    row * FRAMES + column % FRAMES
}

/// Rows of the commando sheets (`andy.png`, `rodrigo.png`).
pub mod commando {
    pub const IDLE: usize = 0;
    pub const IDLE_UP: usize = 1;
    pub const RUN: usize = 2;
    pub const RUN_UP: usize = 3;
    pub const RUN_DOWN: usize = 4;
    pub const SPIN: usize = 5;
    pub const FALL_DOWN: usize = 6;
    pub const DEATH: usize = 7;
}

/// Rows of `soldier.png`.
pub mod soldier {
    pub const RUN: usize = 0;
    pub const AIR: usize = 1;
    pub const DEATH: usize = 2;
}

/// Rows of `sniper.png`: one column per aim angle.
pub mod sniper {
    pub const AIM: usize = 0;
    pub const FIRE: usize = 1;
    pub const DEATH: usize = 2;
    /// Aim of each column, in degrees above the horizontal (facing right).
    pub const ANGLES: [f32; 8] = [-80.0, -60.0, -45.0, -30.0, -15.0, 0.0, 20.0, 45.0];
    /// Rifle muzzle for each column relative to the sprite centre (facing right).
    pub const MUZZLES: [(f32, f32); 8] = [
        (6.7, -8.0),
        (12.7, -5.4),
        (16.5, -2.1),
        (19.3, 2.1),
        (20.9, 7.1),
        (21.2, 12.3),
        (19.5, 19.2),
        (14.2, 26.6),
    ];
}

/// Rows of `turret.png`. The gun has sixteen directions over rows 1-2,
/// counter-clockwise from facing right.
pub mod turret {
    pub const IDLE: usize = 0;
    pub const GUN: usize = 1;
    pub const WRECK: usize = 3;
    pub const DIRECTIONS: usize = 16;
}

/// Rows of `gunship.png`.
pub mod gunship {
    pub const FLY: usize = 0;
    pub const DAMAGED: usize = 1;
}

/// Rows of `projectiles.png`; every projectile points right.
pub mod projectile {
    pub const RIFLE: usize = 0;
    pub const MACHINE: usize = 1;
    pub const SPREAD: usize = 2;
    pub const LASER: usize = 3;
    pub const MISSILE: usize = 4;
    pub const ENEMY: usize = 5;
    pub const BOMB: usize = 6;
    pub const SHELL: usize = 7;
}

/// Rows of `sparks.png`.
pub mod sparks {
    pub const IMPACT: usize = 0;
    pub const MUZZLE: usize = 1;
    pub const EMBER: usize = 2;
}

/// One sprite sheet: an image cut into a grid of equally sized cells.
#[derive(Clone)]
pub struct Sheet {
    pub image: Handle<Image>,
    pub layout: Handle<TextureAtlasLayout>,
    pub cell: Vec2,
}

impl Sheet {
    /// A sprite showing `index` at the sheet's native size.
    pub fn sprite(&self, index: usize) -> Sprite {
        Sprite {
            image: self.image.clone(),
            texture_atlas: Some(TextureAtlas {
                layout: self.layout.clone(),
                index,
            }),
            custom_size: Some(self.cell),
            ..default()
        }
    }
}

/// Steps the sprite through `frames` cells starting at `first`.
#[derive(Component, Clone)]
pub struct Animation {
    pub first: usize,
    pub frames: usize,
    pub fps: f32,
    pub looping: bool,
    pub elapsed: f32,
}

impl Animation {
    pub fn looping(first: usize, frames: usize, fps: f32) -> Self {
        Self {
            first,
            frames,
            fps,
            looping: true,
            elapsed: 0.0,
        }
    }

    pub fn once(first: usize, frames: usize, fps: f32) -> Self {
        Self {
            looping: false,
            ..Self::looping(first, frames, fps)
        }
    }

    /// Start a looping animation partway through, so crowds don't move in
    /// lockstep.
    pub fn offset(mut self, seconds: f32) -> Self {
        self.elapsed = seconds;
        self
    }

    pub fn index(&self) -> usize {
        let step = (self.elapsed * self.fps) as usize;
        let step = if self.looping {
            step % self.frames
        } else {
            step.min(self.frames - 1)
        };
        self.first + step
    }
}

/// Show atlas cell `index`. The sprite is only touched (and its material
/// re-resolved) when the frame really changes.
pub fn set_frame(sprite: &mut Mut<Sprite>, index: usize) {
    if sprite
        .texture_atlas
        .as_ref()
        .is_some_and(|atlas| atlas.index != index)
        && let Some(atlas) = sprite.texture_atlas.as_mut()
    {
        atlas.index = index;
    }
}

fn animate(time: Res<Time>, mut animated: Query<(&mut Animation, &mut Sprite)>) {
    let dt = time.delta_secs();
    for (mut animation, mut sprite) in &mut animated {
        animation.elapsed += dt;
        set_frame(&mut sprite, animation.index());
    }
}

/// Tileable terrain textures; see `level::spawn_stage` for how they combine.
pub struct TerrainArt {
    pub cliff: Handle<Image>,
    pub cliff_left: Handle<Image>,
    pub cliff_right: Handle<Image>,
    pub grass: Handle<Image>,
    pub grass_left: Handle<Image>,
    pub grass_right: Handle<Image>,
    pub stone: Handle<Image>,
    pub stone_left: Handle<Image>,
    pub stone_right: Handle<Image>,
    pub steel: Handle<Image>,
    pub steel_top: Handle<Image>,
    pub steel_left: Handle<Image>,
    pub steel_right: Handle<Image>,
    pub ledge: Handle<Image>,
    pub ledge_left: Handle<Image>,
    pub ledge_right: Handle<Image>,
    pub bridge: Handle<Image>,
    pub bridge_post: Handle<Image>,
}

#[derive(Resource)]
pub struct SpriteAssets {
    /// Andy, Rodrigo.
    pub players: [Sheet; 2],
    pub soldier: Sheet,
    pub sniper: Sheet,
    pub dog: Sheet,
    pub drone: Sheet,
    pub turret: Sheet,
    pub gunship: Sheet,
    pub rotor: Sheet,
    /// One row per pod weapon, in `Weapon::pods()` order.
    pub pod: Sheet,
    /// One row per pod weapon, in `Weapon::pods()` order.
    pub pickup: Sheet,
    pub projectiles: Sheet,
    pub explosion: Sheet,
    pub sparks: Sheet,
    pub water: Sheet,
    pub props: Sheet,
    pub sky: Handle<Image>,
    pub far: Handle<Image>,
    pub mid: Handle<Image>,
    pub near: Handle<Image>,
    pub foreground: Handle<Image>,
    pub terrain: TerrainArt,
    /// A 1x1 white texel for HUD panels and bars.
    pub white: Handle<Image>,
}

impl FromWorld for SpriteAssets {
    fn from_world(world: &mut World) -> Self {
        let server = world.resource::<AssetServer>().clone();
        let white = world.resource_mut::<Assets<Image>>().add(white_image());
        let mut layouts = world.resource_mut::<Assets<TextureAtlasLayout>>();
        let mut sheet = |path: &str, width: u32, height: u32, rows: u32| Sheet {
            image: server.load(crate::embedded_assets::path(path)),
            layout: layouts.add(TextureAtlasLayout::from_grid(
                UVec2::new(width, height),
                FRAMES as u32,
                rows,
                None,
                None,
            )),
            cell: Vec2::new(width as f32, height as f32),
        };

        let players = [
            sheet("sprites/andy.png", 64, 64, 8),
            sheet("sprites/rodrigo.png", 64, 64, 8),
        ];
        let soldier = sheet("sprites/soldier.png", 64, 64, 3);
        let sniper = sheet("sprites/sniper.png", 64, 64, 3);
        let dog = sheet("sprites/dog.png", 64, 48, 1);
        let drone = sheet("sprites/drone.png", 48, 40, 1);
        let turret = sheet("sprites/turret.png", 48, 48, 4);
        let gunship = sheet("sprites/gunship.png", 160, 64, 2);
        let rotor = sheet("sprites/rotor.png", 176, 16, 1);
        let pod = sheet("sprites/pod.png", 40, 32, 4);
        let pickup = sheet("sprites/pickup.png", 32, 32, 4);
        let projectiles = sheet("sprites/projectiles.png", 32, 32, 8);
        let explosion = sheet("fx/explosion.png", 64, 64, 2);
        let sparks = sheet("fx/sparks.png", 16, 16, 3);
        let water = sheet("stage/water.png", 128, 48, 1);
        let props = sheet("stage/props.png", 64, 64, 2);

        let load = |path: &str| server.load(crate::embedded_assets::path(path));
        let terrain = TerrainArt {
            cliff: load("stage/terrain/cliff.png"),
            cliff_left: load("stage/terrain/cliff_left.png"),
            cliff_right: load("stage/terrain/cliff_right.png"),
            grass: load("stage/terrain/grass.png"),
            grass_left: load("stage/terrain/grass_left.png"),
            grass_right: load("stage/terrain/grass_right.png"),
            stone: load("stage/terrain/stone.png"),
            stone_left: load("stage/terrain/stone_left.png"),
            stone_right: load("stage/terrain/stone_right.png"),
            steel: load("stage/terrain/steel.png"),
            steel_top: load("stage/terrain/steel_top.png"),
            steel_left: load("stage/terrain/steel_left.png"),
            steel_right: load("stage/terrain/steel_right.png"),
            ledge: load("stage/terrain/ledge.png"),
            ledge_left: load("stage/terrain/ledge_left.png"),
            ledge_right: load("stage/terrain/ledge_right.png"),
            bridge: load("stage/terrain/bridge.png"),
            bridge_post: load("stage/terrain/bridge_post.png"),
        };

        Self {
            players,
            soldier,
            sniper,
            dog,
            drone,
            turret,
            gunship,
            rotor,
            pod,
            pickup,
            projectiles,
            explosion,
            sparks,
            water,
            props,
            sky: load("stage/sky.png"),
            far: load("stage/far.png"),
            mid: load("stage/mid.png"),
            near: load("stage/near.png"),
            foreground: load("stage/foreground.png"),
            terrain,
            white,
        }
    }
}

fn white_image() -> Image {
    let mut image = Image::new(
        Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        vec![255, 255, 255, 255],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    image
}
