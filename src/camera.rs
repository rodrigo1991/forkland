//! A fixed-size 640×360 playfield letterboxed into the window. The camera only
//! ever scrolls right, following the leading player.

use bevy::camera::{ScalingMode, Viewport};
use bevy::prelude::*;
use bevy::window::{PrimaryWindow, WindowMode};

use crate::AppSystems;
use crate::level::{CAMERA_Y, STAGE_END, VIEW_H, VIEW_W};
use crate::player::Player;
use crate::state::GamePhase;

#[derive(Resource)]
pub struct GameCamera {
    pub x: f32,
    pub shake: f32,
}

impl Default for GameCamera {
    fn default() -> Self {
        Self {
            x: VIEW_W / 2.0,
            shake: 0.0,
        }
    }
}

impl GameCamera {
    pub fn left(&self) -> f32 {
        self.x - VIEW_W / 2.0
    }

    pub fn right(&self) -> f32 {
        self.x + VIEW_W / 2.0
    }

    pub fn shake(&mut self, amount: f32) {
        self.shake = self.shake.max(amount);
    }
}

#[derive(Component)]
struct MainCamera;

pub fn plugin(app: &mut App) {
    app.init_resource::<GameCamera>()
        .insert_resource(ClearColor(Color::srgb(0.10, 0.13, 0.16)))
        .add_systems(Startup, spawn_camera)
        .add_systems(OnEnter(GamePhase::Title), reset_camera)
        .add_systems(
            Update,
            (
                follow.in_set(AppSystems::Simulation),
                (apply_camera, fit_viewport, toggle_fullscreen).in_set(AppSystems::Presentation),
            ),
        );
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::Fixed {
                width: VIEW_W,
                height: VIEW_H,
            },
            ..OrthographicProjection::default_2d()
        }),
        Transform::from_xyz(VIEW_W / 2.0, CAMERA_Y, 100.0),
        MainCamera,
    ));
}

fn reset_camera(mut camera: ResMut<GameCamera>) {
    *camera = GameCamera::default();
}

/// Scroll right only, keeping the leading player slightly ahead of centre.
fn follow(mut camera: ResMut<GameCamera>, players: Query<(&Player, &Transform)>) {
    let mut target = f32::MIN;
    for (player, transform) in &players {
        if player.lives > 0 && !player.dead {
            target = target.max(transform.translation.x);
        }
    }
    if target == f32::MIN {
        return;
    }
    let desired = (target - 40.0).clamp(VIEW_W / 2.0, STAGE_END - VIEW_W / 2.0);
    if desired > camera.x {
        camera.x = desired;
    }
}

fn apply_camera(
    time: Res<Time>,
    mut camera: ResMut<GameCamera>,
    mut main: Query<&mut Transform, With<MainCamera>>,
) {
    camera.shake *= (-time.delta_secs() * 9.0).exp();
    let t = time.elapsed_secs();
    let noise = |seed: f32| ((t * 91.7 + seed).sin() * 43_758.5).fract() * 2.0 - 1.0;
    let jitter = if camera.shake > 0.05 {
        Vec2::new(noise(1.0), noise(2.0)) * camera.shake
    } else {
        Vec2::ZERO
    };
    for mut transform in &mut main {
        transform.translation.x = camera.x + jitter.x;
        transform.translation.y = CAMERA_Y + jitter.y;
    }
}

/// Letterbox the playfield inside whatever window size is active.
fn fit_viewport(
    window: Single<&Window, With<PrimaryWindow>>,
    mut camera: Single<&mut Camera, With<MainCamera>>,
) {
    let size = Vec2::new(
        window.physical_width() as f32,
        window.physical_height() as f32,
    );
    if size.x < 1.0 || size.y < 1.0 {
        return;
    }
    let aspect = VIEW_W / VIEW_H;
    let (width, height) = if size.x / size.y > aspect {
        (size.y * aspect, size.y)
    } else {
        (size.x, size.x / aspect)
    };
    let width = width.floor().max(1.0) as u32;
    let height = height.floor().max(1.0) as u32;
    let position = UVec2::new(
        window.physical_width().saturating_sub(width) / 2,
        window.physical_height().saturating_sub(height) / 2,
    );
    camera.viewport = Some(Viewport {
        physical_position: position,
        physical_size: UVec2::new(width, height),
        depth: 0.0..1.0,
    });
}

/// F or F11 toggles borderless fullscreen; Esc leaves it.
fn toggle_fullscreen(
    keys: Res<ButtonInput<KeyCode>>,
    mut window: Single<&mut Window, With<PrimaryWindow>>,
) {
    let fullscreen = !matches!(window.mode, WindowMode::Windowed);
    if keys.just_pressed(KeyCode::F11)
        || keys.just_pressed(KeyCode::KeyF)
        || (fullscreen && keys.just_pressed(KeyCode::Escape))
    {
        window.mode = if fullscreen {
            WindowMode::Windowed
        } else {
            WindowMode::BorderlessFullscreen(MonitorSelection::Primary)
        };
    }
}
