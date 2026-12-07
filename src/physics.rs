//! Physics helpers shared by players and ground enemies.

use bevy::prelude::*;

use crate::level::Block;

/// Whether two axis-aligned boxes overlap (touching edges do not count).
pub fn overlaps(center: Vec2, half: Vec2, other: Vec2, other_half: Vec2) -> bool {
    (center.x - other.x).abs() < half.x + other_half.x
        && (center.y - other.y).abs() < half.y + other_half.y
}

/// Move a box through the stage, resolving horizontal solids and landing on
/// ground and one-way platforms. Returns whether it ended up standing on
/// something.
pub fn move_body(pos: &mut Vec2, vel: &mut Vec2, half: Vec2, terrain: &[Block], dt: f32) -> bool {
    let mut grounded = false;

    pos.x += vel.x * dt;
    for block in terrain {
        if !block.is_solid() {
            continue;
        }
        let center = (block.min + block.max) / 2.0;
        let block_half = (block.max - block.min) / 2.0;
        if overlaps(*pos, half, center, block_half) {
            if vel.x > 0.0 {
                pos.x = block.min.x - half.x;
            } else if vel.x < 0.0 {
                pos.x = block.max.x + half.x;
            }
            vel.x = 0.0;
        }
    }

    let previous_bottom = pos.y - half.y;
    pos.y += vel.y * dt;
    for block in terrain {
        let center = (block.min + block.max) / 2.0;
        let block_half = (block.max - block.min) / 2.0;
        if !overlaps(*pos, half, center, block_half) {
            continue;
        }
        if vel.y <= 0.0 {
            if previous_bottom >= block.max.y - 0.5 {
                pos.y = block.max.y + half.y;
                vel.y = 0.0;
                grounded = true;
            }
        } else if block.is_solid() {
            pos.y = block.min.y - half.y;
            vel.y = 0.0;
        }
    }

    grounded
}
