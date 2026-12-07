//! The five weapons and the bullets they fire.

use bevy::prelude::*;

use crate::art::SpriteAssets;
use crate::state::RunScoped;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Weapon {
    Rifle,
    Machine,
    Spread,
    Laser,
    Missile,
}

impl Weapon {
    /// The four weapons carried by flying pods, in pod-art order.
    pub fn pods() -> [Weapon; 4] {
        [
            Weapon::Machine,
            Weapon::Spread,
            Weapon::Laser,
            Weapon::Missile,
        ]
    }

    pub fn pod_index(self) -> usize {
        Self::pods()
            .iter()
            .position(|&weapon| weapon == self)
            .unwrap_or(0)
    }

    pub fn name(self) -> &'static str {
        match self {
            Weapon::Rifle => "RIFLE",
            Weapon::Machine => "MACHINE GUN",
            Weapon::Spread => "SPREAD GUN",
            Weapon::Laser => "LASER GUN",
            Weapon::Missile => "CHASE MISSILE",
        }
    }

    pub fn cooldown(self) -> f32 {
        match self {
            Weapon::Rifle => 0.18,
            Weapon::Machine => 0.075,
            Weapon::Spread => 0.24,
            Weapon::Laser => 0.34,
            Weapon::Missile => 0.42,
        }
    }

    pub fn speed(self) -> f32 {
        match self {
            Weapon::Rifle => 540.0,
            Weapon::Machine => 570.0,
            Weapon::Spread => 500.0,
            Weapon::Laser => 950.0,
            Weapon::Missile => 330.0,
        }
    }

    pub fn damage(self) -> i32 {
        match self {
            Weapon::Rifle => 1,
            Weapon::Machine => 1,
            Weapon::Spread => 1,
            Weapon::Laser => 2,
            Weapon::Missile => 4,
        }
    }

    /// Maximum bullets this weapon may have in flight per player.
    pub fn max_shots(self) -> usize {
        match self {
            Weapon::Rifle => 6,
            Weapon::Machine => 14,
            Weapon::Spread => 20,
            Weapon::Laser => 4,
            Weapon::Missile => 6,
        }
    }

    pub fn life(self) -> f32 {
        match self {
            Weapon::Rifle | Weapon::Machine | Weapon::Spread => 0.9,
            Weapon::Laser => 0.6,
            Weapon::Missile => 2.6,
        }
    }

    pub fn pierce(self) -> bool {
        matches!(self, Weapon::Laser)
    }

    pub fn homing(self) -> bool {
        matches!(self, Weapon::Missile)
    }

    fn angles(self) -> &'static [f32] {
        match self {
            Weapon::Spread => &[-0.3, -0.15, 0.0, 0.15, 0.3],
            _ => &[0.0],
        }
    }

    fn shot_look(self, sprites: &SpriteAssets) -> (Handle<Image>, Vec2) {
        match self {
            Weapon::Rifle => (sprites.bullet.clone(), Vec2::new(9.0, 4.0)),
            Weapon::Machine => (sprites.bullet.clone(), Vec2::new(8.0, 3.0)),
            Weapon::Spread => (sprites.bullet.clone(), Vec2::new(7.0, 4.0)),
            Weapon::Laser => (sprites.laser.clone(), Vec2::new(22.0, 4.0)),
            Weapon::Missile => (sprites.missile.clone(), Vec2::new(16.0, 6.0)),
        }
    }
}

#[derive(Component)]
pub struct Shot {
    pub vel: Vec2,
    pub damage: i32,
    pub owner: usize,
    pub pierce: bool,
    pub homing: bool,
    pub life: f32,
    pub hits: Vec<Entity>,
}

pub fn fire(
    commands: &mut Commands,
    sprites: &SpriteAssets,
    pos: Vec2,
    aim: Vec2,
    weapon: Weapon,
    owner: usize,
) {
    let (image, size) = weapon.shot_look(sprites);
    let base = aim.to_angle();
    for &offset in weapon.angles() {
        let direction = Vec2::from_angle(base + offset);
        commands.spawn((
            RunScoped,
            Shot {
                vel: direction * weapon.speed(),
                damage: weapon.damage(),
                owner,
                pierce: weapon.pierce(),
                homing: weapon.homing(),
                life: weapon.life(),
                hits: Vec::new(),
            },
            Sprite {
                image: image.clone(),
                custom_size: Some(size),
                ..default()
            },
            Transform::from_xyz(pos.x, pos.y, 3.0)
                .with_rotation(Quat::from_rotation_z(direction.to_angle())),
        ));
    }
}
