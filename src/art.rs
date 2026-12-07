//! Every sprite in the game is painted in code: chunky NES-style characters
//! drawn from ASCII grids, plus canvas-built backdrops, vehicles and effects.

use bevy::asset::RenderAssetUsages;
use bevy::image::{Image, ImageSampler};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

pub fn plugin(app: &mut App) {
    app.init_resource::<SpriteAssets>();
}

#[derive(Resource)]
pub struct SpriteAssets {
    /// [character][frame]; frames are idle, run A, run B, jump.
    pub players: [[Handle<Image>; 4]; 2],
    pub gun: Handle<Image>,
    pub runner: [Handle<Image>; 2],
    pub sniper: Handle<Image>,
    pub turret_base: Handle<Image>,
    pub turret_barrel: Handle<Image>,
    pub dog: [Handle<Image>; 2],
    pub drone: Handle<Image>,
    pub heli: Handle<Image>,
    pub rotor: Handle<Image>,
    pub pod: [Handle<Image>; 4],
    pub icon: [Handle<Image>; 4],
    pub bullet: Handle<Image>,
    pub laser: Handle<Image>,
    pub missile: Handle<Image>,
    pub enemy_bullet: Handle<Image>,
    pub fireball: Handle<Image>,
    pub particle: Handle<Image>,
    pub white: Handle<Image>,
    pub sky: Handle<Image>,
    pub far_hills: Handle<Image>,
    pub near_hills: Handle<Image>,
}

impl FromWorld for SpriteAssets {
    fn from_world(world: &mut World) -> Self {
        let mut images = world.resource_mut::<Assets<Image>>();
        let mut add = |image: Image| images.add(image);

        let andy = player_palette(
            [232, 192, 96],
            [240, 176, 128],
            [42, 88, 184],
            [30, 60, 136],
        );
        let rodrigo = player_palette([48, 24, 16], [224, 160, 112], [46, 122, 58], [30, 82, 40]);
        let enemy = player_palette([70, 80, 64], [214, 164, 120], [122, 42, 42], [92, 30, 30]);

        let players = [
            [
                add(grid_image(&player_rows(0), &andy)),
                add(grid_image(&player_rows(1), &andy)),
                add(grid_image(&player_rows(2), &andy)),
                add(grid_image(&player_rows(3), &andy)),
            ],
            [
                add(grid_image(&player_rows(0), &rodrigo)),
                add(grid_image(&player_rows(1), &rodrigo)),
                add(grid_image(&player_rows(2), &rodrigo)),
                add(grid_image(&player_rows(3), &rodrigo)),
            ],
        ];

        let runner = [
            add(grid_image(&player_rows(1), &enemy)),
            add(grid_image(&player_rows(2), &enemy)),
        ];

        let pod_letters = ['M', 'S', 'L', 'F'];
        let pod: [Handle<Image>; 4] =
            std::array::from_fn(|index| add(pod_image(pod_letters[index], false)));
        let icon: [Handle<Image>; 4] =
            std::array::from_fn(|index| add(pod_image(pod_letters[index], true)));

        Self {
            players,
            gun: add(gun_image()),
            runner,
            sniper: add(grid_image(&sniper_rows(), &enemy)),
            turret_base: add(turret_base_image()),
            turret_barrel: add(turret_barrel_image()),
            dog: [add(dog_image(0)), add(dog_image(1))],
            drone: add(drone_image()),
            heli: add(heli_image()),
            rotor: add(rotor_image()),
            pod,
            icon,
            bullet: add(bullet_image(rgb(255, 236, 140), rgb(255, 255, 255))),
            laser: add(laser_image()),
            missile: add(missile_image()),
            enemy_bullet: add(bullet_image(rgb(255, 96, 48), rgb(255, 190, 90))),
            fireball: add(fireball_image()),
            particle: add(soft_dot_image(4)),
            white: add(white_image()),
            sky: add(sky_image()),
            far_hills: add(hills_image(true)),
            near_hills: add(hills_image(false)),
        }
    }
}

fn rgba_image(width: u32, height: u32, pixels: Vec<u8>, sampler: ImageSampler) -> Image {
    let mut image = Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = sampler;
    image
}

struct Canvas {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

impl Canvas {
    fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            pixels: vec![0; (width * height * 4) as usize],
        }
    }

    fn filled(width: u32, height: u32, color: [u8; 4]) -> Self {
        let mut pixels = Vec::with_capacity((width * height * 4) as usize);
        for _ in 0..width * height {
            pixels.extend_from_slice(&color);
        }
        Self {
            width,
            height,
            pixels,
        }
    }

    fn set(&mut self, x: i32, y: i32, color: [u8; 4]) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        let index = ((y as u32 * self.width + x as u32) * 4) as usize;
        self.pixels[index..index + 4].copy_from_slice(&color);
    }

    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: [u8; 4]) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.set(xx, yy, color);
            }
        }
    }

    fn text(&mut self, x: i32, y: i32, text: &str, scale: i32, color: [u8; 4]) {
        let mut cursor = x;
        for ch in text.chars() {
            if let Some(rows) = glyph(ch) {
                for (row_index, row) in rows.iter().enumerate() {
                    for column in 0..5 {
                        if row & (1 << (4 - column)) != 0 {
                            self.rect(
                                cursor + column * scale,
                                y + row_index as i32 * scale,
                                scale,
                                scale,
                                color,
                            );
                        }
                    }
                }
            }
            cursor += 6 * scale;
        }
    }

    fn image(self) -> Image {
        rgba_image(
            self.width,
            self.height,
            self.pixels,
            ImageSampler::nearest(),
        )
    }
}

fn rgb(r: u8, g: u8, b: u8) -> [u8; 4] {
    [r, g, b, 255]
}

fn mix(a: [u8; 4], b: [u8; 4], t: f32) -> [u8; 4] {
    let t = t.clamp(0.0, 1.0);
    let channel = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t) as u8;
    [
        channel(a[0], b[0]),
        channel(a[1], b[1]),
        channel(a[2], b[2]),
        255,
    ]
}

fn grid_image(rows: &[&str], palette: &[(char, [u8; 4])]) -> Image {
    let height = rows.len() as u32;
    let width = rows.iter().map(|row| row.len()).max().unwrap_or(0) as u32;
    let mut canvas = Canvas::new(width, height);
    for (y, row) in rows.iter().enumerate() {
        for (x, ch) in row.chars().enumerate() {
            if ch == '.' {
                continue;
            }
            if let Some((_, color)) = palette.iter().find(|(key, _)| *key == ch) {
                canvas.set(x as i32, y as i32, *color);
            }
        }
    }
    canvas.image()
}

fn player_palette(
    hair: [u8; 3],
    skin: [u8; 3],
    shirt: [u8; 3],
    pants: [u8; 3],
) -> Vec<(char, [u8; 4])> {
    let mut palette = vec![
        ('h', [hair[0], hair[1], hair[2], 255]),
        ('f', [skin[0], skin[1], skin[2], 255]),
        ('e', [24, 16, 12, 255]),
        (
            's',
            [
                skin[0].saturating_sub(20),
                skin[1].saturating_sub(24),
                skin[2].saturating_sub(20),
                255,
            ],
        ),
        ('b', [shirt[0], shirt[1], shirt[2], 255]),
        ('l', [pants[0], pants[1], pants[2], 255]),
        ('B', [26, 20, 18, 255]),
    ];
    palette.push(('g', [70, 74, 80, 255]));
    palette
}

fn player_rows(frame: usize) -> Vec<&'static str> {
    let mut rows = vec![
        "...hhhhhh...",
        "..hhhhhhhh..",
        "..hffffffh..",
        "..hfeffefh..",
        "...ffffff...",
        "...ffffff...",
        "..bbbbbbbb..",
        ".bbbbbbbbbb.",
        ".sbbbbbbbbs.",
        ".sbbbbbbbbs.",
        "..bbbbbbbb..",
        "..bbbbbbbb..",
        "..bbbbbbbb..",
    ];
    rows.extend_from_slice(match frame {
        0 => &[
            "..llllllll..",
            "..lll..lll..",
            "..ll....ll..",
            "..ll....ll..",
            "..ll....ll..",
            "..ll....ll..",
            ".bbb....bbb.",
        ],
        1 => &[
            "..llllllll..",
            "..lll..lll..",
            ".ll......ll.",
            ".ll......ll.",
            "ll........ll",
            "ll........ll",
            "bb........bb",
        ],
        2 => &[
            "..llllllll..",
            "..lll..lll..",
            "..ll....ll..",
            "...ll..ll...",
            "...ll..ll...",
            "...ll..ll...",
            "..bbb..bbb..",
        ],
        _ => &[
            "..llllllll..",
            "..lll..lll..",
            ".lll....lll.",
            ".ll......ll.",
            "............",
            "............",
            "............",
        ],
    });
    rows
}

fn sniper_rows() -> Vec<&'static str> {
    vec![
        "...hhhhhh...",
        "..hhhhhhhh..",
        "..hffffffh..",
        "..hfeffefh..",
        "...ffffff...",
        "..bbbbbbbb..",
        ".bbbbbbbbbb.",
        ".sbrrrrrrrr.",
        ".sbbbbbbbbs.",
        "..bbbbbbbb..",
        "..llllllll..",
        ".ll......ll.",
        "ll........ll",
        "ll........ll",
        "............",
        "............",
        "............",
    ]
}

fn gun_image() -> Image {
    let rows = [
        "....gggggggggggg",
        "gggggGGGGGGGGGGg",
        "gggggggggggggggg",
        "....gggg....gggg",
    ];
    grid_image(&rows, &[('g', rgb(38, 42, 50)), ('G', rgb(120, 128, 140))])
}

fn turret_base_image() -> Image {
    let rows = [
        "......rr........",
        "....bbbbbb......",
        "...bbbbbbbb.....",
        "..bbbbbbbbbb....",
        "..bbbbbbbbbb....",
        ".bbbbbbbbbbbb...",
        ".bbbbbbbbbbbb...",
        "..bbbbbbbbbb....",
        "...bbbbbbbb.....",
        "....bbbbbb......",
        "...gggggggg.....",
        "..gggggggggg....",
    ];
    grid_image(
        &rows,
        &[
            ('r', rgb(220, 60, 48)),
            ('b', rgb(74, 82, 88)),
            ('g', rgb(40, 46, 52)),
        ],
    )
}

fn turret_barrel_image() -> Image {
    let rows = [
        "gggggggggggg",
        "ggGGGGGGGGGg",
        "ggGGGGGGGGGg",
        "gggggggggggg",
    ];
    grid_image(&rows, &[('g', rgb(40, 46, 52)), ('G', rgb(112, 120, 128))])
}

fn dog_image(frame: usize) -> Image {
    let mut rows = vec![
        "..............t.",
        ".hh..........hh.",
        "..bbbbbbbbbbbb..",
        ".bbbbbbbbbbbbbb.",
        ".bbbbbbbbbbbbbb.",
        ".bbbbbbbbbbbbbb.",
    ];
    rows.extend_from_slice(if frame == 0 {
        &["..bb..bb..bb..b.", "..bb..bb..bb....", "..bb..bb..bb...."]
    } else {
        &["..bb..bb..bb..b.", ".bb..bb..bb.....", ".bb..bb..bb....."]
    });
    grid_image(
        &rows,
        &[
            ('b', rgb(96, 68, 42)),
            ('h', rgb(58, 40, 26)),
            ('t', rgb(96, 68, 42)),
        ],
    )
}

fn drone_image() -> Image {
    let rows = [
        "..r........r....",
        ".rrr......rrr...",
        "....bbbbbb......",
        "..bbbbbbbbbb....",
        ".bbbbbbbbbbbb...",
        "....bbbbbb......",
        ".....g..g.......",
        "................",
    ];
    grid_image(
        &rows,
        &[
            ('r', rgb(120, 128, 136)),
            ('b', rgb(58, 64, 72)),
            ('g', rgb(210, 60, 50)),
        ],
    )
}

fn pod_image(letter: char, icon: bool) -> Image {
    let mut canvas = Canvas::new(12, 12);
    let body = if icon {
        rgb(44, 52, 64)
    } else {
        rgb(216, 224, 232)
    };
    let edge = if icon {
        rgb(220, 70, 56)
    } else {
        rgb(70, 90, 110)
    };
    let ink = if icon {
        rgb(255, 240, 180)
    } else {
        rgb(32, 38, 46)
    };
    if icon {
        canvas.rect(1, 1, 10, 10, edge);
        canvas.rect(2, 2, 8, 8, body);
    } else {
        canvas.rect(2, 0, 8, 12, edge);
        canvas.rect(3, 1, 6, 10, body);
        canvas.rect(4, 2, 4, 8, rgb(244, 248, 252));
    }
    canvas.text(3, 3, &letter.to_string(), 1, ink);
    canvas.image()
}

fn bullet_image(core: [u8; 4], glow: [u8; 4]) -> Image {
    let mut canvas = Canvas::new(4, 2);
    canvas.rect(0, 0, 4, 2, core);
    canvas.rect(3, 0, 1, 2, glow);
    canvas.image()
}

fn laser_image() -> Image {
    let mut canvas = Canvas::new(10, 2);
    canvas.rect(0, 0, 10, 2, rgb(80, 240, 255));
    canvas.rect(1, 0, 8, 1, rgb(230, 255, 255));
    canvas.image()
}

fn missile_image() -> Image {
    let rows = ["...gggg.", "..gGGGGg", ".ffgggg.", "..gGGGGg", "...gggg."];
    grid_image(
        &rows,
        &[
            ('g', rgb(56, 62, 70)),
            ('G', rgb(170, 180, 190)),
            ('f', rgb(255, 150, 50)),
        ],
    )
}

fn fireball_image() -> Image {
    let size = 32u32;
    let center = (size as f32 - 1.0) * 0.5;
    let mut canvas = Canvas::new(size, size);
    for y in 0..size {
        for x in 0..size {
            let dx = (x as f32 - center) / center;
            let dy = (y as f32 - center) / center;
            let distance = (dx * dx + dy * dy).sqrt();
            if distance >= 1.0 {
                continue;
            }
            let heat = (1.0 - distance * distance).powf(0.6);
            let mottle =
                0.85 + 0.15 * ((dx * 9.0 + dy * 5.0).sin() * (dx * 3.0 - dy * 7.0).cos()).abs();
            let alpha = (heat.powf(1.2) * 255.0).clamp(0.0, 255.0) as u8;
            let green = ((70.0 + 185.0 * heat) * mottle).clamp(0.0, 255.0) as u8;
            let blue = ((10.0 + 190.0 * heat.powi(3)) * mottle).clamp(0.0, 255.0) as u8;
            canvas.set(x as i32, y as i32, [255, green, blue, alpha]);
        }
    }
    canvas.image()
}

fn soft_dot_image(size: u32) -> Image {
    let center = (size as f32 - 1.0) * 0.5;
    let mut canvas = Canvas::new(size, size);
    for y in 0..size {
        for x in 0..size {
            let dx = (x as f32 - center) / center;
            let dy = (y as f32 - center) / center;
            let glow = (1.0 - (dx * dx + dy * dy).sqrt()).clamp(0.0, 1.0).powf(1.4);
            let alpha = (glow * 255.0) as u8;
            canvas.set(x as i32, y as i32, [255, 255, 255, alpha]);
        }
    }
    canvas.image()
}

fn white_image() -> Image {
    rgba_image(1, 1, vec![255, 255, 255, 255], ImageSampler::nearest())
}

fn heli_image() -> Image {
    let mut c = Canvas::new(80, 32);
    let olive = rgb(58, 72, 50);
    let dark = rgb(36, 46, 34);
    let light = rgb(82, 98, 70);
    let glass = rgb(70, 120, 150);

    // Tail boom and fin.
    c.rect(58, 16, 20, 5, olive);
    c.rect(70, 8, 4, 10, dark);
    c.rect(74, 12, 4, 6, olive);
    // Fuselage.
    c.rect(10, 12, 50, 12, olive);
    c.rect(8, 16, 56, 6, olive);
    c.rect(12, 9, 40, 4, light);
    c.rect(14, 24, 44, 2, dark);
    // Cockpit glass.
    c.rect(11, 13, 18, 7, glass);
    c.rect(12, 14, 7, 3, rgb(140, 190, 210));
    // Engine housing.
    c.rect(36, 6, 18, 6, dark);
    c.rect(38, 4, 14, 3, light);
    // Nose gun.
    c.rect(2, 20, 10, 3, dark);
    c.rect(0, 21, 3, 1, rgb(200, 200, 190));
    // Skids.
    c.rect(22, 28, 26, 2, dark);
    c.rect(24, 26, 2, 3, dark);
    c.rect(44, 26, 2, 3, dark);
    // Red Falk insignia.
    c.rect(44, 14, 8, 6, rgb(176, 44, 40));
    c.rect(46, 15, 4, 4, rgb(236, 220, 200));
    c.rect(47, 16, 2, 2, rgb(176, 44, 40));
    c.image()
}

fn rotor_image() -> Image {
    let mut c = Canvas::new(96, 2);
    c.rect(0, 0, 96, 1, rgb(44, 48, 52));
    c.rect(44, 0, 8, 2, rgb(120, 126, 130));
    c.image()
}

fn sky_image() -> Image {
    let mut c = Canvas::filled(640, 360, rgb(0, 0, 0));
    let top = rgb(64, 80, 102);
    let horizon = rgb(178, 196, 204);
    for y in 0..280 {
        let t = (y as f32 / 280.0).powf(1.25);
        c.rect(0, y, 640, 1, mix(top, horizon, t));
    }
    // Overcast cloud banks.
    for (x, y, w) in [
        (60, 40, 130),
        (260, 24, 170),
        (470, 58, 120),
        (150, 96, 90),
        (390, 110, 140),
    ] {
        c.rect(x, y, w, 10, rgb(214, 224, 228));
        c.rect(x + 12, y - 6, w - 30, 8, rgb(226, 234, 238));
        c.rect(x + 6, y + 10, w - 20, 4, rgb(188, 202, 208));
    }
    // Sea to the horizon line.
    for y in 268..360 {
        let t = (y - 268) as f32 / 92.0;
        c.rect(0, y, 640, 1, mix(rgb(84, 116, 128), rgb(40, 62, 76), t));
    }
    for x in (0..640).step_by(7) {
        let y = 286 + (x * 13) % 46;
        c.rect(x, y, 5, 1, rgb(132, 160, 168));
    }
    // A distant radio mast on the horizon.
    c.rect(512, 176, 2, 92, rgb(54, 66, 74));
    c.rect(506, 186, 14, 2, rgb(54, 66, 74));
    c.rect(500, 206, 26, 2, rgb(54, 66, 74));
    c.rect(510, 176, 6, 3, rgb(220, 90, 60));
    c.image()
}

fn hills_image(far: bool) -> Image {
    let height = if far { 220 } else { 160 };
    let mut c = Canvas::new(960, height);
    let (body, ridge, rock) = if far {
        (rgb(62, 82, 88), rgb(78, 100, 104), rgb(96, 112, 112))
    } else {
        (rgb(52, 74, 56), rgb(66, 92, 66), rgb(90, 96, 74))
    };
    let ridge_height = |xf: f32| {
        if far {
            118.0 + 34.0 * (xf * 0.008).sin() + 18.0 * (xf * 0.021 + 1.4).cos()
        } else {
            62.0 + 26.0 * (xf * 0.011 + 0.7).sin() + 14.0 * (xf * 0.033).cos()
        }
    };
    for x in 0..960 {
        let xf = x as f32;
        let h = ridge_height(xf);
        let top = height as i32 - h as i32;
        c.rect(x, top, 1, height as i32 - top, body);
        c.rect(x, top, 1, 3, ridge);
    }
    // A few rocky outcrops and tussock patches.
    for (x, y, w) in [
        (120, 54, 34),
        (420, 40, 28),
        (700, 58, 40),
        (250, 20, 24),
        (820, 18, 30),
    ] {
        let top = height as i32 - ridge_height(x as f32) as i32;
        let base = top + 3 + (y as i32 % 12);
        c.rect(x, base, w, 7, rock);
        c.rect(x + 4, base - 4, w - 8, 5, rock);
    }
    for x in (30..930).step_by(53) {
        let base = height as i32 - 18 - (x * 7) % 22;
        c.rect(
            x,
            base,
            2,
            5,
            if far {
                rgb(46, 62, 68)
            } else {
                rgb(38, 58, 40)
            },
        );
    }
    c.image()
}

/// 5×7 glyphs for the letters that appear inside pods and icons.
fn glyph(ch: char) -> Option<[u8; 7]> {
    Some(match ch.to_ascii_uppercase() {
        'M' => [
            0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001,
        ],
        'S' => [
            0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110,
        ],
        'L' => [
            0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111,
        ],
        'F' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000,
        ],
        _ => return None,
    })
}
