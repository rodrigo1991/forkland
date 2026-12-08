use std::path::{Path, PathBuf};

use bevy::asset::io::embedded::EmbeddedAssetRegistry;
use bevy::prelude::App;

/// Prefix for every embedded path, matching the crate name the loader asks for
/// in [`path`]. `EmbeddedAssetRegistry` looks paths up exactly, so the prefix
/// must be present on both sides.
const PREFIX: &str = "forkland";

pub fn register(app: &mut App) {
    macro_rules! embed {
        ($path:literal) => {
            app.world()
                .resource::<EmbeddedAssetRegistry>()
                .insert_asset(
                    PathBuf::new(),
                    &Path::new(PREFIX).join($path),
                    include_bytes!(concat!("../assets/", $path)).as_slice(),
                );
        };
    }

    embed!("audio/stage_theme.ogg");
    embed!("fx/explosion.png");
    embed!("fx/sparks.png");
    embed!("sprites/andy.png");
    embed!("sprites/dog.png");
    embed!("sprites/drone.png");
    embed!("sprites/gunship.png");
    embed!("sprites/pickup.png");
    embed!("sprites/pod.png");
    embed!("sprites/projectiles.png");
    embed!("sprites/rodrigo.png");
    embed!("sprites/rotor.png");
    embed!("sprites/sniper.png");
    embed!("sprites/soldier.png");
    embed!("sprites/turret.png");
    embed!("stage/far.png");
    embed!("stage/foreground.png");
    embed!("stage/mid.png");
    embed!("stage/near.png");
    embed!("stage/props.png");
    embed!("stage/sky.png");
    embed!("stage/water.png");
    embed!("stage/terrain/bridge.png");
    embed!("stage/terrain/bridge_post.png");
    embed!("stage/terrain/cliff.png");
    embed!("stage/terrain/cliff_left.png");
    embed!("stage/terrain/cliff_right.png");
    embed!("stage/terrain/grass.png");
    embed!("stage/terrain/grass_left.png");
    embed!("stage/terrain/grass_right.png");
    embed!("stage/terrain/ledge.png");
    embed!("stage/terrain/ledge_left.png");
    embed!("stage/terrain/ledge_right.png");
    embed!("stage/terrain/steel.png");
    embed!("stage/terrain/steel_left.png");
    embed!("stage/terrain/steel_right.png");
    embed!("stage/terrain/steel_top.png");
    embed!("stage/terrain/stone.png");
    embed!("stage/terrain/stone_left.png");
    embed!("stage/terrain/stone_right.png");
}

pub fn path(path: &str) -> String {
    format!("embedded://{PREFIX}/{path}")
}
