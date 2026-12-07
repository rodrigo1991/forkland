//! Title, mission briefing, in-game HUD, pause overlay and results screens.

use bevy::color::Alpha;
use bevy::prelude::*;
use bevy::sprite::Anchor;

use crate::AppSystems;
use crate::art::SpriteAssets;
use crate::boss::Boss;
use crate::camera::GameCamera;
use crate::level::{CAMERA_Y, VIEW_H, VIEW_W};
use crate::player::Player;
use crate::state::{GamePhase, Pause, Session};

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(GamePhase::Title), spawn_title)
        .add_systems(OnEnter(GamePhase::Story), spawn_story)
        .add_systems(OnEnter(GamePhase::Playing), spawn_hud)
        .add_systems(OnEnter(GamePhase::GameOver), spawn_game_over)
        .add_systems(OnEnter(GamePhase::Victory), spawn_victory)
        .add_systems(OnEnter(Pause::Paused), spawn_pause)
        .add_systems(
            Update,
            (follow_hud, update_title_select, blink, update_hud).in_set(AppSystems::Presentation),
        );
}

/// Offsets are relative to the centre of the playfield.
#[derive(Component)]
struct HudOffset(Vec2);

#[derive(Component)]
struct Blink {
    speed: f32,
}

#[derive(Component)]
struct TitleSelect;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum HudSlot {
    P1Lives,
    P2Lives,
    P1Weapon,
    P2Weapon,
    BossName,
    Banner,
}

#[derive(Component)]
struct BossBarFill;

#[derive(Component)]
struct BossBarBack;

fn text(
    commands: &mut Commands,
    spawned: &mut Vec<Entity>,
    content: &str,
    offset: Vec2,
    size: f32,
    color: Color,
    anchor: Anchor,
    z: f32,
) -> Entity {
    let entity = commands
        .spawn((
            HudOffset(offset),
            Text2d::new(content),
            TextFont {
                font_size: size.into(),
                ..default()
            },
            TextColor(color),
            anchor,
            Transform::from_xyz(0.0, 0.0, z),
        ))
        .id();
    spawned.push(entity);
    entity
}

fn panel(
    commands: &mut Commands,
    spawned: &mut Vec<Entity>,
    alpha: f32,
    z: f32,
    sprites: &SpriteAssets,
) {
    let entity = commands
        .spawn((
            HudOffset(Vec2::ZERO),
            Sprite {
                image: sprites.white.clone(),
                color: Color::srgba(0.02, 0.03, 0.05, alpha),
                custom_size: Some(Vec2::new(VIEW_W, VIEW_H)),
                ..default()
            },
            Transform::from_xyz(0.0, 0.0, z),
        ))
        .id();
    spawned.push(entity);
}

/// Tag every entity of a screen so leaving the state cleans it up.
fn finish<S: States>(commands: &mut Commands, spawned: &[Entity], state: S) {
    for &entity in spawned {
        commands.entity(entity).insert(DespawnOnExit(state.clone()));
    }
}

fn spawn_title(mut commands: Commands, sprites: Res<SpriteAssets>) {
    let mut spawned = Vec::new();
    panel(&mut commands, &mut spawned, 0.42, 9.0, &sprites);

    text(
        &mut commands,
        &mut spawned,
        "FORKLAND",
        Vec2::new(0.0, 118.0),
        62.0,
        Color::srgb(0.98, 0.84, 0.42),
        Anchor::CENTER,
        10.0,
    );
    text(
        &mut commands,
        &mut spawned,
        "OPERATION: SEA LION BEACH",
        Vec2::new(0.0, 78.0),
        17.0,
        Color::srgb(0.86, 0.94, 1.0),
        Anchor::CENTER,
        10.0,
    );
    text(
        &mut commands,
        &mut spawned,
        "THE RED FALKS ARMY HAS SEIZED THE FALKLAND ISLANDS.",
        Vec2::new(0.0, 48.0),
        12.0,
        Color::srgb(0.90, 0.90, 0.86),
        Anchor::CENTER,
        10.0,
    );
    text(
        &mut commands,
        &mut spawned,
        "ANDY AND RODRIGO MUST LIBERATE THEM AT ALL COSTS.",
        Vec2::new(0.0, 32.0),
        12.0,
        Color::srgb(0.90, 0.90, 0.86),
        Anchor::CENTER,
        10.0,
    );

    let select = commands
        .spawn((
            HudOffset(Vec2::new(0.0, -16.0)),
            TitleSelect,
            Text2d::new(""),
            TextFont {
                font_size: 20.0.into(),
                ..default()
            },
            TextColor(Color::srgb(1.0, 0.95, 0.70)),
            Anchor::CENTER,
            Transform::from_xyz(0.0, 0.0, 10.0),
        ))
        .id();
    spawned.push(select);

    text(
        &mut commands,
        &mut spawned,
        "A / D  OR  LEFT / RIGHT  CHANGE COMMANDO",
        Vec2::new(0.0, -44.0),
        11.0,
        Color::srgb(0.70, 0.76, 0.78),
        Anchor::CENTER,
        10.0,
    );

    let prompt = text(
        &mut commands,
        &mut spawned,
        "PRESS SPACE / J / PAD START TO DEPLOY",
        Vec2::new(0.0, -78.0),
        16.0,
        Color::srgb(0.55, 0.95, 0.65),
        Anchor::CENTER,
        10.0,
    );
    commands.entity(prompt).insert(Blink { speed: 3.0 });
    text(
        &mut commands,
        &mut spawned,
        "ENTER / PAD 2 START JOINS AS RODRIGO (2 PLAYERS)",
        Vec2::new(0.0, -102.0),
        11.0,
        Color::srgb(0.85, 0.72, 0.50),
        Anchor::CENTER,
        10.0,
    );
    text(
        &mut commands,
        &mut spawned,
        "P1  WASD MOVE   J FIRE   SPACE JUMP      P2  ARROWS   . FIRE   / JUMP",
        Vec2::new(0.0, -128.0),
        10.0,
        Color::srgb(0.58, 0.64, 0.66),
        Anchor::CENTER,
        10.0,
    );
    text(
        &mut commands,
        &mut spawned,
        "PADS  STICK / D-PAD MOVE   SOUTH OR RIGHT TRIGGER FIRE   EAST JUMP   START PAUSE",
        Vec2::new(0.0, -144.0),
        10.0,
        Color::srgb(0.58, 0.64, 0.66),
        Anchor::CENTER,
        10.0,
    );

    finish(&mut commands, &spawned, GamePhase::Title);
}

fn spawn_story(mut commands: Commands, sprites: Res<SpriteAssets>, session: Res<Session>) {
    let mut spawned = Vec::new();
    panel(&mut commands, &mut spawned, 0.58, 9.0, &sprites);

    text(
        &mut commands,
        &mut spawned,
        "MISSION 01",
        Vec2::new(0.0, 128.0),
        22.0,
        Color::srgb(0.95, 0.78, 0.38),
        Anchor::CENTER,
        10.0,
    );
    text(
        &mut commands,
        &mut spawned,
        "SEA LION BEACH",
        Vec2::new(0.0, 94.0),
        36.0,
        Color::srgb(0.96, 0.94, 0.88),
        Anchor::CENTER,
        10.0,
    );

    let lines = [
        "THE RED FALKS ARMY HAS OVERRUN THE FALKLAND ISLANDS.",
        "GUNSHIPS PATROL THE COAST AND TURRETS HOLD THE ROAD",
        "TO THE CAPITAL. THE ISLANDERS ARE COUNTING ON YOU.",
        "",
        "ANDY  \"THE STALLION\"  (SYLVESTER STALLONE)",
        "RODRIGO  \"THE MOUNTAIN\"  (ARNOLD SCHWARZENEGGER)",
        "",
        "HIT THE BEACH AT DAWN AND LIBERATE THE ISLANDS",
        "AT ALL COSTS.",
    ];
    for (index, line) in lines.iter().enumerate() {
        let color = if (4..=5).contains(&index) {
            Color::srgb(0.82, 0.90, 0.66)
        } else {
            Color::srgb(0.90, 0.90, 0.86)
        };
        text(
            &mut commands,
            &mut spawned,
            line,
            Vec2::new(0.0, 48.0 - index as f32 * 15.0),
            11.0,
            color,
            Anchor::CENTER,
            10.0,
        );
    }

    text(
        &mut commands,
        &mut spawned,
        if session.players == 2 {
            "DEPLOYING: ANDY + RODRIGO"
        } else if session.character == 0 {
            "DEPLOYING: ANDY"
        } else {
            "DEPLOYING: RODRIGO"
        },
        Vec2::new(0.0, -108.0),
        13.0,
        Color::srgb(0.62, 0.86, 0.94),
        Anchor::CENTER,
        10.0,
    );

    let prompt = text(
        &mut commands,
        &mut spawned,
        "PRESS SPACE / START TO HIT THE BEACH",
        Vec2::new(0.0, -136.0),
        15.0,
        Color::srgb(0.55, 0.95, 0.65),
        Anchor::CENTER,
        10.0,
    );
    commands.entity(prompt).insert(Blink { speed: 3.0 });

    finish(&mut commands, &spawned, GamePhase::Story);
}

fn spawn_hud(mut commands: Commands, sprites: Res<SpriteAssets>, session: Res<Session>) {
    let mut spawned = Vec::new();

    let slot = |commands: &mut Commands,
                spawned: &mut Vec<Entity>,
                kind: HudSlot,
                content: &str,
                offset: Vec2,
                size: f32,
                color: Color,
                anchor: Anchor| {
        let entity = commands
            .spawn((
                HudOffset(offset),
                kind,
                Text2d::new(content),
                TextFont {
                    font_size: size.into(),
                    ..default()
                },
                TextColor(color),
                anchor,
                Transform::from_xyz(0.0, 0.0, 10.0),
            ))
            .id();
        spawned.push(entity);
    };

    slot(
        &mut commands,
        &mut spawned,
        HudSlot::P1Lives,
        "P1 ANDY  x3",
        Vec2::new(-300.0, -150.0),
        14.0,
        Color::srgb(0.72, 0.92, 1.0),
        Anchor::CENTER_LEFT,
    );
    slot(
        &mut commands,
        &mut spawned,
        HudSlot::P1Weapon,
        "RIFLE",
        Vec2::new(-300.0, -168.0),
        11.0,
        Color::srgb(0.98, 0.86, 0.46),
        Anchor::CENTER_LEFT,
    );
    if session.players >= 2 {
        slot(
            &mut commands,
            &mut spawned,
            HudSlot::P2Lives,
            "P2 RODRIGO  x3",
            Vec2::new(300.0, -150.0),
            14.0,
            Color::srgb(0.78, 1.0, 0.72),
            Anchor::CENTER_RIGHT,
        );
        slot(
            &mut commands,
            &mut spawned,
            HudSlot::P2Weapon,
            "RIFLE",
            Vec2::new(300.0, -168.0),
            11.0,
            Color::srgb(0.98, 0.86, 0.46),
            Anchor::CENTER_RIGHT,
        );
    }

    // Boss health bar, hidden until the gunship shows up.
    let back = commands
        .spawn((
            HudOffset(Vec2::new(0.0, 152.0)),
            BossBarBack,
            Sprite {
                image: sprites.white.clone(),
                color: Color::srgba(0.05, 0.06, 0.08, 0.8),
                custom_size: Some(Vec2::new(324.0, 14.0)),
                ..default()
            },
            Transform::from_xyz(0.0, 0.0, 10.0),
            Visibility::Hidden,
        ))
        .id();
    spawned.push(back);
    let fill = commands
        .spawn((
            HudOffset(Vec2::new(-158.0, 152.0)),
            BossBarFill,
            Sprite {
                image: sprites.white.clone(),
                color: Color::srgb(0.85, 0.22, 0.18),
                custom_size: Some(Vec2::new(316.0, 9.0)),
                ..default()
            },
            Anchor::CENTER_LEFT,
            Transform::from_xyz(0.0, 0.0, 10.5),
            Visibility::Hidden,
        ))
        .id();
    spawned.push(fill);
    let name = commands
        .spawn((
            HudOffset(Vec2::new(0.0, 165.0)),
            HudSlot::BossName,
            Text2d::new("RED FALKS GUNSHIP"),
            TextFont {
                font_size: 10.0.into(),
                ..default()
            },
            TextColor(Color::srgb(0.95, 0.62, 0.55)),
            Anchor::CENTER,
            Transform::from_xyz(0.0, 0.0, 10.0),
            Visibility::Hidden,
        ))
        .id();
    spawned.push(name);

    let banner = commands
        .spawn((
            HudOffset(Vec2::new(0.0, 40.0)),
            HudSlot::Banner,
            Text2d::new("STAGE 1  -  SEA LION BEACH"),
            TextFont {
                font_size: 24.0.into(),
                ..default()
            },
            TextColor(Color::srgb(0.98, 0.90, 0.60)),
            Anchor::CENTER,
            Transform::from_xyz(0.0, 0.0, 10.0),
        ))
        .id();
    spawned.push(banner);

    finish(&mut commands, &spawned, GamePhase::Playing);
}

fn spawn_pause(mut commands: Commands, sprites: Res<SpriteAssets>) {
    let mut spawned = Vec::new();
    panel(&mut commands, &mut spawned, 0.62, 19.0, &sprites);
    text(
        &mut commands,
        &mut spawned,
        "PAUSED",
        Vec2::new(0.0, 16.0),
        42.0,
        Color::srgb(0.96, 0.92, 0.72),
        Anchor::CENTER,
        20.0,
    );
    text(
        &mut commands,
        &mut spawned,
        "P / START TO RESUME",
        Vec2::new(0.0, -26.0),
        14.0,
        Color::srgb(0.72, 0.80, 0.84),
        Anchor::CENTER,
        20.0,
    );
    finish(&mut commands, &spawned, Pause::Paused);
}

fn spawn_game_over(mut commands: Commands, sprites: Res<SpriteAssets>) {
    let mut spawned = Vec::new();
    panel(&mut commands, &mut spawned, 0.68, 19.0, &sprites);
    text(
        &mut commands,
        &mut spawned,
        "MISSION FAILED",
        Vec2::new(0.0, 46.0),
        44.0,
        Color::srgb(0.94, 0.30, 0.24),
        Anchor::CENTER,
        20.0,
    );
    text(
        &mut commands,
        &mut spawned,
        "THE RED FALKS STILL HOLD THE ISLANDS.",
        Vec2::new(0.0, 2.0),
        14.0,
        Color::srgb(0.90, 0.88, 0.82),
        Anchor::CENTER,
        20.0,
    );
    text(
        &mut commands,
        &mut spawned,
        "ANDY AND RODRIGO WILL BE BACK.",
        Vec2::new(0.0, -18.0),
        12.0,
        Color::srgb(0.70, 0.72, 0.70),
        Anchor::CENTER,
        20.0,
    );
    let prompt = text(
        &mut commands,
        &mut spawned,
        "PRESS SPACE / START TO TRY AGAIN",
        Vec2::new(0.0, -62.0),
        15.0,
        Color::srgb(0.55, 0.95, 0.65),
        Anchor::CENTER,
        20.0,
    );
    commands.entity(prompt).insert(Blink { speed: 3.0 });
    finish(&mut commands, &spawned, GamePhase::GameOver);
}

fn spawn_victory(mut commands: Commands, sprites: Res<SpriteAssets>) {
    let mut spawned = Vec::new();
    panel(&mut commands, &mut spawned, 0.58, 19.0, &sprites);
    text(
        &mut commands,
        &mut spawned,
        "MISSION COMPLETE",
        Vec2::new(0.0, 56.0),
        44.0,
        Color::srgb(0.62, 0.96, 0.52),
        Anchor::CENTER,
        20.0,
    );
    text(
        &mut commands,
        &mut spawned,
        "THE GUNSHIP IS DOWN. THE RED FALKS ARE ON THE RUN.",
        Vec2::new(0.0, 12.0),
        14.0,
        Color::srgb(0.92, 0.92, 0.86),
        Anchor::CENTER,
        20.0,
    );
    text(
        &mut commands,
        &mut spawned,
        "THE FALKLAND ISLANDS ARE FREE.",
        Vec2::new(0.0, -8.0),
        12.0,
        Color::srgb(0.78, 0.86, 0.72),
        Anchor::CENTER,
        20.0,
    );
    text(
        &mut commands,
        &mut spawned,
        "ANDY AND RODRIGO FLY HOME AS HEROES.",
        Vec2::new(0.0, -26.0),
        12.0,
        Color::srgb(0.78, 0.86, 0.72),
        Anchor::CENTER,
        20.0,
    );
    let prompt = text(
        &mut commands,
        &mut spawned,
        "PRESS SPACE / START FOR A NEW MISSION",
        Vec2::new(0.0, -68.0),
        15.0,
        Color::srgb(0.55, 0.95, 0.65),
        Anchor::CENTER,
        20.0,
    );
    commands.entity(prompt).insert(Blink { speed: 3.0 });
    finish(&mut commands, &spawned, GamePhase::Victory);
}

fn follow_hud(camera: Res<GameCamera>, mut elements: Query<(&HudOffset, &mut Transform)>) {
    for (offset, mut transform) in &mut elements {
        transform.translation.x = camera.x + offset.0.x;
        transform.translation.y = CAMERA_Y + offset.0.y;
    }
}

fn update_title_select(session: Res<Session>, mut select: Query<&mut Text2d, With<TitleSelect>>) {
    for mut text in &mut select {
        let next = match session.character {
            0 => "P1 COMMANDO:  < ANDY  -  SYLVESTER STALLONE >",
            _ => "P1 COMMANDO:  < RODRIGO  -  ARNOLD SCHWARZENEGGER >",
        };
        if text.0 != next {
            text.0 = next.to_string();
        }
    }
}

fn blink(time: Res<Time>, mut items: Query<(&Blink, &mut TextColor)>) {
    for (blink, mut color) in &mut items {
        let value = 0.35 + 0.65 * (time.elapsed_secs() * blink.speed).sin().abs();
        color.0.set_alpha(value);
    }
}

#[allow(clippy::too_many_arguments)]
fn update_hud(
    time: Res<Time>,
    mut session: ResMut<Session>,
    players: Query<&Player>,
    bosses: Query<&Boss>,
    mut texts: Query<
        (&HudSlot, &mut Text2d, &mut TextColor, &mut Visibility),
        (Without<BossBarFill>, Without<BossBarBack>),
    >,
    mut fills: Query<(&mut Sprite, &mut Visibility), (With<BossBarFill>, Without<BossBarBack>)>,
    mut backs: Query<&mut Visibility, (With<BossBarBack>, Without<BossBarFill>)>,
) {
    session.intro = (session.intro - time.delta_secs()).max(0.0);

    let mut roster: [Option<&Player>; 2] = [None, None];
    for player in &players {
        if let Some(slot) = roster.get_mut(player.index) {
            *slot = Some(player);
        }
    }
    let boss = bosses.iter().next();

    for (slot, mut text, mut color, mut visibility) in &mut texts {
        match *slot {
            HudSlot::P1Lives => {
                if let Some(player) = roster[0] {
                    let next = format!(
                        "P1 {}  x{}",
                        if player.character == 0 {
                            "ANDY"
                        } else {
                            "RODRIGO"
                        },
                        player.lives
                    );
                    if text.0 != next {
                        text.0 = next;
                    }
                }
            }
            HudSlot::P2Lives => {
                if let Some(player) = roster[1] {
                    let next = format!(
                        "P2 {}  x{}",
                        if player.character == 0 {
                            "ANDY"
                        } else {
                            "RODRIGO"
                        },
                        player.lives
                    );
                    if text.0 != next {
                        text.0 = next;
                    }
                }
            }
            HudSlot::P1Weapon => {
                if let Some(player) = roster[0] {
                    if text.0 != player.weapon.name() {
                        text.0 = player.weapon.name().to_string();
                    }
                }
            }
            HudSlot::P2Weapon => {
                if let Some(player) = roster[1] {
                    if text.0 != player.weapon.name() {
                        text.0 = player.weapon.name().to_string();
                    }
                }
            }
            HudSlot::BossName => {
                *visibility = if boss.is_some() {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
            }
            HudSlot::Banner => {
                let alpha = (session.intro / 0.7).clamp(0.0, 1.0);
                color.0.set_alpha(alpha);
                *visibility = if alpha > 0.01 {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
            }
        }
    }

    let boss_visible = boss.is_some();
    for mut visibility in &mut backs {
        *visibility = if boss_visible {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    for (mut sprite, mut visibility) in &mut fills {
        *visibility = if boss_visible {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if let Some(boss) = boss {
            let fraction = boss.hp as f32 / boss.max_hp as f32;
            sprite.custom_size = Some(Vec2::new(316.0 * fraction.clamp(0.0, 1.0), 9.0));
            sprite.color = if fraction < 0.3 {
                Color::srgb(0.96, 0.60, 0.20)
            } else {
                Color::srgb(0.85, 0.22, 0.18)
            };
        }
    }
}
