"""Stage art: the dawn sky over the sea, parallax jungle layers, the river,
foreground foliage, terrain textures and props.

Parallax layers are seamless horizontally: elements are drawn at x - W, x and
x + W so whatever crosses one edge reappears on the other.
"""

import math

import numpy as np

from core import BAYER4, Canvas, Mat, add, fbm, lerp_color, put, ramp, value_noise

VIEW_W, VIEW_H = 640, 360
HORIZON = 232  # screen row of the sea horizon (world y = 48)
SUN = (150.0, 96.0)
LAYER_W = 1024


def bayer(h, w):
    yy, xx = np.mgrid[0:h, 0:w]
    return BAYER4[yy % 4, xx % 4]


def gradient(stops, n):
    """Sample a piecewise-linear colour gradient (stops at t in [0,1])."""
    out = []
    for i in range(n):
        t = i / (n - 1)
        for (t0, c0), (t1, c1) in zip(stops, stops[1:]):
            if t0 <= t <= t1:
                out.append(lerp_color(c0, c1, (t - t0) / max(t1 - t0, 1e-6)))
                break
    return np.array(out, dtype=float)


def dithered(index_f, palette, dither):
    """Ordered-dither a fractional palette index into palette colours."""
    n = len(palette)
    idx = np.clip(np.floor(index_f + (dither - 0.5)), 0, n - 1).astype(int)
    return palette[idx]


def periodic(x, w, terms, seed):
    """A smooth 1D profile that repeats every `w` pixels."""
    rng = np.random.default_rng(seed)
    total = np.zeros_like(x, dtype=float)
    for k, amp in terms:
        total += amp * np.sin(2 * math.pi * k * x / w + rng.uniform(0, math.tau))
    return total


def rgba(rgb, alpha=None):
    h, w = rgb.shape[:2]
    out = np.zeros((h, w, 4), dtype=np.uint8)
    out[..., :3] = np.clip(rgb, 0, 255).astype(np.uint8)
    out[..., 3] = 255 if alpha is None else alpha
    return out


# -- sky ---------------------------------------------------------------------------------


def sky():
    w, h = VIEW_W, VIEW_H
    yy, xx = np.mgrid[0:h, 0:w].astype(float)
    dith = bayer(h, w)
    sky_pal = gradient(
        [
            (0.0, (14, 16, 44)),
            (0.25, (30, 28, 72)),
            (0.50, (74, 48, 104)),
            (0.70, (146, 74, 112)),
            (0.83, (214, 112, 104)),
            (0.93, (248, 164, 108)),
            (1.0, (255, 214, 150)),
        ],
        26,
    )
    t = np.clip(yy / HORIZON, 0, 1) ** 1.15
    sun_d = np.hypot(xx - SUN[0], (yy - SUN[1]) * 1.4)
    glow = np.clip(1.0 - sun_d / 150.0, 0, 1) ** 2
    t = np.clip(t + glow * 0.3, 0, 1)
    rgb = dithered(t * (len(sky_pal) - 1), sky_pal, dith)

    # Stars fading out towards the dawn.
    rng = np.random.default_rng(11)
    for _ in range(90):
        x = rng.integers(0, w)
        y = int(abs(rng.normal(0, 45)))
        if y < 120 and np.hypot(x - SUN[0], y - SUN[1]) > 140:
            bright = 1.0 - y / 120
            rgb[y, x] = lerp_color((120, 110, 160), (255, 255, 240), bright)
            if bright > 0.8 and rng.random() < 0.3:
                for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                    if 0 <= x + dx < w and 0 <= y + dy < h:
                        rgb[y + dy, x + dx] = lerp_color(rgb[y + dy, x + dx], (200, 200, 255), 0.5)

    # Long dawn cloud streaks, lit from below by the low sun.
    cloud_pal = np.array(
        [(44, 36, 78), (70, 50, 96), (112, 66, 112), (170, 92, 120), (226, 132, 118), (255, 184, 138), (255, 228, 184)],
        dtype=float,
    )
    noise = value_noise(w, h, 40, 30, seed=5)
    clouds = [
        (90, 40, 150, 7), (330, 28, 190, 6), (560, 58, 130, 6), (220, 92, 210, 8),
        (480, 118, 180, 7), (40, 140, 160, 6), (300, 158, 240, 7), (600, 176, 120, 5),
        (150, 196, 150, 4), (430, 204, 170, 4), (40, 220, 90, 3), (560, 222, 100, 3),
    ]
    for cx, cy, length, thick in clouds:
        field = np.full((h, w), -1.0)
        lobes = max(3, length // 40)
        for k in range(lobes):
            ox = cx - length / 2 + (k + 0.5) * length / lobes
            oy = cy + (k % 2) * 2 - 1
            rx = length / lobes * 0.9
            ry = thick * (0.8 + 0.4 * ((k * 7) % 3) / 2)
            for shift in (-w, 0, w):
                d = ((xx - ox - shift) / rx) ** 2 + ((yy - oy) / ry) ** 2
                field = np.maximum(field, 1.0 - d)
        field = field + (noise - 0.5) * 0.45
        mask = field > 0.05
        if not mask.any():
            continue
        v = np.clip((yy - (cy - thick)) / (2.0 * thick), 0, 1)  # 0 top .. 1 underside
        height_light = np.clip(cy / HORIZON, 0, 1)
        near_sun = np.clip(1.0 - np.abs(xx - SUN[0]) / 360.0, 0, 1)
        level = (0.8 + v * 2.4) * (0.5 + height_light * 0.9) + near_sun * 1.4 + field * 1.2
        rgb[mask] = dithered(level, cloud_pal, dith)[mask]

    # The sun, half risen behind thin haze.
    sun_disc = np.hypot(xx - SUN[0], yy - SUN[1])
    rgb[(sun_disc < 21) & (yy < HORIZON)] = (255, 236, 176)
    rgb[(sun_disc < 18) & (yy < HORIZON)] = (255, 250, 222)
    for band_y in (SUN[1] + 6, SUN[1] + 11, SUN[1] + 15, SUN[1] + 19):
        sel = (sun_disc < 21) & (np.abs(yy - band_y) < 0.6)
        rgb[sel] = (255, 206, 140)

    # The sea below the horizon, with the sun's broken reflection.
    sea_pal = gradient(
        [(0.0, (196, 128, 136)), (0.12, (122, 86, 128)), (0.4, (58, 58, 104)), (1.0, (18, 30, 62))],
        18,
    )
    st = np.clip((yy - HORIZON) / (h - HORIZON), 0, 1) ** 0.8
    sea = dithered(st * (len(sea_pal) - 1), sea_pal, dith)
    # Wave dashes grow longer and sparser towards the viewer.
    rng = np.random.default_rng(9)
    for y in range(HORIZON + 2, h):
        depth = (y - HORIZON) / (h - HORIZON)
        for _ in range(int(10 + 26 * depth)):
            length = int(2 + depth * 12 * rng.uniform(0.5, 1.5))
            x0 = rng.integers(0, w)
            near_sun = abs(x0 - SUN[0]) < 8 + depth * 60
            color = (255, 210, 140) if near_sun and rng.random() < 0.8 else lerp_color(sea[y, x0], (176, 150, 200), 0.55)
            if near_sun and rng.random() < 0.3:
                color = (255, 246, 210)
            sea[y, x0 : min(w, x0 + length)] = color
    below = yy >= HORIZON
    rgb[below] = sea[below]
    rgb[HORIZON] = lerp_color((255, 220, 170), (220, 150, 140), 0.3)
    return rgba(rgb)


# -- far islands ---------------------------------------------------------------------------

FAR_H = 112


def far_islands():
    w, h = LAYER_W, FAR_H
    xs = np.arange(w, dtype=float)
    yy, xx = np.mgrid[0:h, 0:w].astype(float)
    dith = bayer(h, w)
    out = np.zeros((h, w, 4), dtype=np.uint8)

    back = 46 + periodic(xs, w, [(1, 16), (2, 10), (3, 7), (5, 5), (9, 3), (17, 1.5)], seed=1)
    back = np.maximum(back, 8)
    peaks = [(420, 74, 70), (640, 86, 90), (900, 54, 60), (90, 40, 50)]
    for px, ph, pw in peaks:
        for shift in (-w, 0, w):
            back = np.maximum(back, ph * np.exp(-(((xs - px - shift) / pw) ** 2)) + 6 * np.sin(xs * 0.21) * np.exp(-(((xs - px - shift) / pw) ** 2)))
    front = 20 + periodic(xs, w, [(2, 6), (3, 5), (7, 3), (13, 2), (29, 1)], seed=2)

    back_pal = np.array([(96, 70, 120), (116, 84, 132), (138, 98, 140), (168, 116, 148)], dtype=float)
    front_pal = np.array([(62, 50, 96), (78, 60, 108), (96, 72, 118), (122, 88, 130)], dtype=float)

    for profile, pal, base_level in ((back, back_pal, 1.0), (front, front_pal, 0.8)):
        top = h - profile
        slope = np.gradient(profile)
        inside = yy >= top[None, :]
        depth = yy - top[None, :]
        lit = np.clip(slope * 1.6, -1, 1)[None, :]  # rising to the right faces the sun on the left
        level = base_level + lit * 1.2 - depth / 40.0 + (h - yy) / h * 0.6
        rgb = dithered(np.clip(level, 0, len(pal) - 1), pal, dith)
        rim = inside & (depth < 1.5)
        out[inside, :3] = rgb[inside].astype(np.uint8)
        out[inside, 3] = 255
        out[rim, :3] = np.minimum(255, rgb[rim] + 30).astype(np.uint8)

    # Haze pooling at the waterline.
    haze = (yy > h - 10) & (out[..., 3] > 0)
    k = ((yy - (h - 10)) / 10.0)[haze]
    out[haze, :3] = (out[haze, :3] * (1 - k[:, None] * 0.5) + np.array([200, 140, 150]) * k[:, None] * 0.5).astype(np.uint8)

    # A radio mast and a lighthouse on the front ridge.
    for mx in (300, 790):
        base_y = int(h - front[mx])
        for y in range(base_y - 34, base_y):
            put(out, mx, y, (52, 42, 80))
        for k in range(0, 34, 8):
            put(out, mx - 1, base_y - k, (52, 42, 80))
            put(out, mx + 1, base_y - k, (52, 42, 80))
        put(out, mx, base_y - 35, (255, 80, 60))
    lx = 560
    base_y = int(h - front[lx])
    for y in range(base_y - 18, base_y):
        width = 2 if y > base_y - 12 else 1
        for x in range(lx - width, lx + width + 1):
            put(out, x, y, (220, 210, 220) if (y // 3) % 2 == 0 else (190, 60, 70))
    put(out, lx, base_y - 19, (255, 240, 180))
    return out


# -- jungle ----------------------------------------------------------------------------------


def bezier(p0, p1, p2, t):
    a = (1 - t) * (1 - t)
    b = 2 * (1 - t) * t
    c = t * t
    return (a * p0[0] + b * p1[0] + c * p2[0], a * p0[1] + b * p1[1] + c * p2[1])


def bezier_tangent(p0, p1, p2, t):
    dx = 2 * (1 - t) * (p1[0] - p0[0]) + 2 * t * (p2[0] - p1[0])
    dy = 2 * (1 - t) * (p1[1] - p0[1]) + 2 * t * (p2[1] - p1[1])
    length = math.hypot(dx, dy) or 1.0
    return (dx / length, dy / length)


def frond(cv, start, angle, length, droop, leaf, rib, layer, rng, leaflet=9.0, width=1.3, z=0.0):
    """A palm/fern frond: a drooping spine lined with leaflets."""
    p0 = start
    p1 = add(start, (math.cos(angle), math.sin(angle)), length * 0.55)
    p2 = add(add(start, (math.cos(angle), math.sin(angle)), length), (0.0, droop))
    steps = max(6, int(length / 3))
    for k in range(steps):
        t = (k + 0.5) / steps
        p = bezier(p0, p1, p2, t)
        tx, ty = bezier_tangent(p0, p1, p2, t)
        for side in (-1, 1):
            nx, ny = -ty * side, tx * side
            dx = nx * 0.72 + tx * 0.62
            dy = ny * 0.72 + ty * 0.62 + 0.55
            norm_len = math.hypot(dx, dy) or 1.0
            size = leaflet * (1.0 - 0.62 * t) * rng.uniform(0.8, 1.15)
            tip = (p[0] + dx / norm_len * size, p[1] + dy / norm_len * size)
            cv.capsule(p, tip, width, width * 0.45, leaf, layer, z + t)
    for k in range(steps):
        a = bezier(p0, p1, p2, k / steps)
        b = bezier(p0, p1, p2, (k + 1) / steps)
        cv.capsule(a, b, width * 0.75, width * 0.6, rib, layer, z + 2.0)


def palm(cv, base, height, lean, mats, layer, rng, scale=1.0, fronds=9):
    trunk, ring, leaf, rib, nut = mats
    crown = (base[0] + lean * height, base[1] - height)
    ctrl = (base[0] + lean * height * 0.1, base[1] - height * 0.55)
    steps = max(8, int(height / 6))
    r0, r1 = 4.6 * scale, 2.6 * scale
    prev = base
    for k in range(1, steps + 1):
        t = k / steps
        p = bezier(base, ctrl, crown, t)
        cv.capsule(prev, p, r0 + (r1 - r0) * (t - 1 / steps), r0 + (r1 - r0) * t, trunk, layer)
        prev = p
    # Ring scars down the trunk.
    for k in range(2, steps * 2):
        t = k / (steps * 2)
        p = bezier(base, ctrl, crown, t)
        tx, ty = bezier_tangent(base, ctrl, crown, t)
        r = (r0 + (r1 - r0) * t) * 1.1
        cv.shade_capsule((p[0] - ty * r, p[1] + tx * r), (p[0] + ty * r, p[1] - tx * r), 0.55, -0.32, only=[trunk])
    for k in range(3):
        cv.ellipse(add(crown, (rng.uniform(-3, 3) * scale, rng.uniform(1, 4) * scale)), 2.2 * scale, 2.2 * scale, 0, nut, layer, z=3.0)
    for k in range(fronds):
        a = math.radians(-180 + (k + 0.5) * 180 / fronds + rng.uniform(-8, 8))
        length = height * rng.uniform(0.32, 0.42) * (0.75 + 0.25 * math.sin(abs(a)))
        droop = length * rng.uniform(0.35, 0.7)
        frond(cv, crown, a, length, droop, leaf, rib, layer, rng, leaflet=9.0 * scale, width=1.3 * scale, z=4.0)
    for side in (-1, 1):
        a = math.radians(90 - side * 70)
        frond(cv, crown, a, height * 0.22, height * 0.12, leaf, rib, layer, rng, leaflet=7.0 * scale, width=1.2 * scale, z=3.0)


def leaf_clump(cv, c, rx, ry, mat, layer, rng, size=3.2, density=0.22, z=0.0, tilt_strength=0.6):
    count = int(rx * ry * density)
    for _ in range(count):
        a = rng.uniform(0, math.tau)
        r = math.sqrt(rng.uniform(0, 1))
        x = c[0] + math.cos(a) * r * rx
        y = c[1] + math.sin(a) * r * ry
        v = (y - c[1]) / max(ry, 1e-3)
        cv.ellipse((x, y), size * rng.uniform(0.8, 1.3), size * rng.uniform(0.45, 0.7), rng.uniform(0, math.pi),
                   mat, layer, z=z + (1.0 - abs(v)) * 3.0, tilt=(-0.2 * tilt_strength, v * tilt_strength))


def tiled_canvas(w, h, draw):
    """Render `draw(cv, dx)` three times so the result wraps horizontally."""
    cv = Canvas(w, h)
    for dx in (-w, 0, w):
        draw(cv, dx)
    return cv


MID_H = 240


def mid_jungle():
    rng_seed = 31
    leaf = Mat((58, 104, 104), lo=0.5, hi=1.25, rim=0.4, shadow_hue=0.62)
    leaf_dark = Mat((40, 78, 88), lo=0.5, hi=1.2, rim=0.3, shadow_hue=0.62)
    rib = Mat((46, 80, 86), lo=0.5, hi=1.15)
    trunk = Mat((86, 80, 98), lo=0.5, hi=1.2)
    nut = Mat((80, 70, 70), lo=0.5, hi=1.2)

    def draw(cv, dx):
        rng = np.random.default_rng(rng_seed)
        # Tree line.
        for k in range(18):
            x = k * LAYER_W / 18 + rng.uniform(-20, 20) + dx
            top = rng.uniform(150, 182)
            leaf_clump(cv, (x, top + 34), rng.uniform(34, 52), rng.uniform(26, 36), leaf_dark, 0, rng, size=3.6, density=0.2)
        for k in range(9):
            x = k * LAYER_W / 9 + rng.uniform(-30, 30) + dx
            base = (x, MID_H + 6.0)
            height = rng.uniform(140, 200)
            palm(cv, base, height, rng.uniform(-0.12, 0.12), (trunk, trunk, leaf, rib, nut), 1, rng, scale=0.8, fronds=8)
        for k in range(14):
            x = k * LAYER_W / 14 + rng.uniform(-24, 24) + dx
            top = rng.uniform(176, 200)
            leaf_clump(cv, (x, top + 30), rng.uniform(30, 44), rng.uniform(20, 30), leaf, 2, rng, size=3.4, density=0.22)

    cv = tiled_canvas(LAYER_W, MID_H, draw)
    img = cv.render(outline=False, inner=False)
    # Atmospheric haze: lift the far layer towards the dawn sky colour.
    haze = np.array([150, 120, 150], dtype=float)
    yy = np.arange(MID_H)[:, None]
    k = 0.32 + 0.18 * (1 - yy / MID_H)
    opaque = img[..., 3] > 0
    mixed = img[..., :3] * (1 - k[..., None]) + haze * k[..., None]
    img[..., :3] = np.where(opaque[..., None], mixed, img[..., :3]).astype(np.uint8)
    return img


NEAR_H = 300


def near_jungle():
    leaf = Mat((52, 118, 66), lo=0.38, hi=1.3, rim=0.45)
    leaf_dark = Mat((34, 86, 56), lo=0.38, hi=1.25, rim=0.35)
    rib = Mat((60, 96, 50), lo=0.4, hi=1.2)
    trunk = Mat((112, 86, 64), lo=0.38, hi=1.3, rim=0.4)
    nut = Mat((120, 92, 50), lo=0.4, hi=1.3)
    broad = Mat((44, 104, 62), lo=0.38, hi=1.3, rim=0.4)
    vine = Mat((54, 92, 46), lo=0.4, hi=1.3)

    def draw(cv, dx):
        rng = np.random.default_rng(57)
        # Back canopy mass.
        for k in range(12):
            x = k * LAYER_W / 12 + rng.uniform(-30, 30) + dx
            leaf_clump(cv, (x, rng.uniform(150, 190)), rng.uniform(46, 64), rng.uniform(40, 56), leaf_dark, 0, rng, size=4.4, density=0.24)
        # Palms.
        for k in range(7):
            x = k * LAYER_W / 7 + rng.uniform(-40, 40) + dx
            height = rng.uniform(190, 250)
            palm(cv, (x, NEAR_H + 10.0), height, rng.uniform(-0.18, 0.18), (trunk, trunk, leaf, rib, nut), 2, rng, scale=1.1, fronds=10)
            # Vines hanging from the crown.
            crown = (x + 0.0, NEAR_H + 10.0 - height)
            for v in range(2):
                vx = crown[0] + rng.uniform(-24, 24)
                length = rng.uniform(30, 70)
                prev = (vx, crown[1] + 8)
                for s in range(1, 8):
                    p = (vx + math.sin(s * 0.9 + v) * 2.0, crown[1] + 8 + length * s / 7)
                    cv.capsule(prev, p, 1.0, 1.0, vine, 3)
                    prev = p
        # Broad-leaf undergrowth.
        for k in range(16):
            x = k * LAYER_W / 16 + rng.uniform(-20, 20) + dx
            leaf_clump(cv, (x, rng.uniform(250, 272)), rng.uniform(36, 50), rng.uniform(26, 34), broad, 4, rng, size=4.6, density=0.2)
        for k in range(10):
            x = rng.uniform(0, LAYER_W) + dx
            base = (x, rng.uniform(262, 282))
            for f in range(5):
                a = math.radians(-150 + f * 30 + rng.uniform(-10, 10))
                frond(cv, base, a, rng.uniform(26, 40), rng.uniform(10, 20), leaf, rib, 5, rng, leaflet=6.0, width=1.2)

    cv = tiled_canvas(LAYER_W, NEAR_H, draw)
    img = cv.render(outline=True, inner=True, outline_scale=0.45, lit_scale=0.6)
    # Push the layer back a little so gameplay sprites stay readable.
    haze = np.array([34, 36, 62], dtype=float)
    opaque = img[..., 3] > 0
    img[opaque, :3] = (img[opaque, :3] * 0.72 + haze * 0.28).astype(np.uint8)
    return img


# -- river -------------------------------------------------------------------------------------

WATER_W, WATER_H = 128, 48


def water_frames():
    """Eight looping frames of the river under the cliffs."""
    pal = gradient([(0.0, (70, 124, 178)), (0.25, (40, 84, 146)), (1.0, (14, 30, 70))], 10)
    frames = []
    yy, xx = np.mgrid[0:WATER_H, 0:WATER_W].astype(float)
    dith = bayer(WATER_H, WATER_W)
    rng = np.random.default_rng(19)
    row_phase = rng.uniform(0, math.tau, WATER_H // 2 + 1)
    row_dir = rng.choice([-1.0, 1.0, 1.0], WATER_H // 2 + 1)
    phase = row_phase[(yy // 2).astype(int)]
    direction = row_dir[(yy // 2).astype(int)]
    for i in range(8):
        ph = i / 8 * math.tau
        surface = 3.0 + 1.2 * np.sin(xx * math.tau / 64 + ph) + 0.6 * np.sin(xx * math.tau / 32 - ph * 2)
        depth = (yy - surface) / (WATER_H - surface)
        rgb = dithered(np.clip(depth, 0, 1) * (len(pal) - 1), pal, dith)
        ripple = np.sin(xx * math.tau / 32 + phase + direction * ph)
        long_wave = np.sin(xx * math.tau / 64 + phase * 0.5 - ph)
        band = (ripple > 0.82 - depth * 0.3) & (depth > 0.06)
        rgb[band] = rgb[band] * 0.5 + np.array([140, 180, 228]) * 0.5
        pink = band & (long_wave > 0.6) & (depth < 0.5)
        rgb[pink] = (206, 166, 204)
        alpha = np.where(yy >= surface, 255, 0).astype(np.uint8)
        foam = (yy >= surface) & (yy < surface + 1.4)
        rgb[foam] = (226, 240, 252)
        crest = (yy >= surface + 1.4) & (yy < surface + 2.6)
        rgb[crest] = (130, 180, 226)
        frames.append(rgba(rgb, alpha))
    return [frames]


# -- foreground foliage ---------------------------------------------------------------------

FG_H = 96


def foreground():
    leaf = Mat((34, 62, 48), lo=0.35, hi=1.25, rim=0.6, shadow_hue=0.6)
    rib = Mat((26, 48, 38), lo=0.4, hi=1.2)
    blade = Mat((40, 70, 44), lo=0.35, hi=1.3, rim=0.6)
    broad = Mat((30, 58, 50), lo=0.35, hi=1.3, rim=0.6, shadow_hue=0.6)

    def draw(cv, dx):
        rng = np.random.default_rng(77)
        x = 0.0
        while x < LAYER_W:
            kind = rng.integers(0, 3)
            base = (x + dx, FG_H + 4.0)
            if kind == 0:
                for f in range(7):
                    a = math.radians(-160 + f * 23 + rng.uniform(-8, 8))
                    frond(cv, base, a, rng.uniform(30, 52), rng.uniform(14, 26), leaf, rib, 2, rng, leaflet=7.0, width=1.5)
            elif kind == 1:
                for b in range(int(rng.integers(9, 16))):
                    bx = base[0] + rng.uniform(-14, 14)
                    height = rng.uniform(18, 58)
                    bend = rng.uniform(-14, 14)
                    tip = (bx + bend, FG_H - height)
                    cv.poly([(bx - 2.2, FG_H + 2), (bx + 2.2, FG_H + 2), tip], blade, 1, puff=1.5)
            else:
                for l in range(int(rng.integers(3, 6))):
                    stem_top = (base[0] + rng.uniform(-18, 18), FG_H - rng.uniform(22, 48))
                    cv.capsule(base, stem_top, 1.4, 1.0, rib, 0)
                    size = rng.uniform(9, 15)
                    rot = rng.uniform(-0.9, 0.9)
                    cv.ellipse(stem_top, size, size * 0.5, rot, broad, 3, rz=size * 0.3, tilt=(-0.2, -0.3))
                    cv.shade_capsule(add(stem_top, (-size * 0.8 * math.cos(rot), -size * 0.8 * math.sin(rot))),
                                     add(stem_top, (size * 0.8 * math.cos(rot), size * 0.8 * math.sin(rot))), 0.6, -0.3, only=[broad])
            x += rng.uniform(70, 150)
        # Low grass along the very bottom.
        for k in range(160):
            bx = rng.uniform(0, LAYER_W) + dx
            height = rng.uniform(6, 20)
            cv.poly([(bx - 1.8, FG_H + 2), (bx + 1.8, FG_H + 2), (bx + rng.uniform(-5, 5), FG_H - height)], blade, 4, puff=1.0)

    cv = tiled_canvas(LAYER_W, FG_H, draw)
    return cv.render(outline=True, inner=True, outline_scale=0.4, lit_scale=0.5)


# -- terrain textures ----------------------------------------------------------------------------


def lit_heightmap(height, pal, strength=1.6, dither=0.9, bias=None):
    """Shade a heightmap from the top-left and dither it onto a palette."""
    gy, gx = np.gradient(height)
    nx, ny, nz = -gx * strength, -gy * strength, np.ones_like(height)
    length = np.sqrt(nx * nx + ny * ny + nz * nz)
    light = np.array([-0.6, -0.7, 0.55])
    light = light / np.linalg.norm(light)
    lum = (nx * light[0] + ny * light[1] + nz * light[2]) / length
    level = (lum - 0.2) * 1.6 * (len(pal) - 1)
    if bias is not None:
        level = level + bias
    h, w = height.shape
    return dithered(np.clip(level, 0, len(pal) - 1), np.array(pal, dtype=float), bayer(h, w) * dither + 0.5 * (1 - dither))


def wrap_gradient(height):
    """np.gradient that treats the image as a torus, so tiles stay seamless."""
    padded = np.pad(height, 1, mode="wrap")
    gy, gx = np.gradient(padded)
    return gy[1:-1, 1:-1], gx[1:-1, 1:-1]


CLIFF_PAL = [(46, 36, 44), (70, 54, 56), (98, 76, 68), (128, 102, 84), (156, 128, 100), (186, 160, 124), (214, 192, 150)]
STONE_PAL = [(44, 44, 58), (66, 66, 80), (92, 92, 102), (120, 120, 126), (148, 148, 148), (178, 176, 168), (206, 204, 190)]
GRASS_PAL = [(22, 52, 40), (34, 78, 46), (52, 108, 52), (78, 140, 58), (114, 172, 70), (160, 204, 96), (206, 232, 140)]
MOSS = (70, 112, 58)


def tile_lit(height, pal, strength=1.6, bias=None):
    gy, gx = wrap_gradient(height)
    nx, ny, nz = -gx * strength, -gy * strength, np.ones_like(height)
    length = np.sqrt(nx * nx + ny * ny + nz * nz)
    light = np.array([-0.6, -0.7, 0.55])
    light = light / np.linalg.norm(light)
    lum = (nx * light[0] + ny * light[1] + nz * light[2]) / length
    level = (lum - 0.15) * 1.7 * (len(pal) - 1)
    if bias is not None:
        level = level + bias
    h, w = height.shape
    return dithered(np.clip(level, 0, len(pal) - 1), np.array(pal, dtype=float), bayer(h, w))


def cliff_height(w, h, seed):
    yy, xx = np.mgrid[0:h, 0:w].astype(float)
    wobble = (value_noise(w, h, 2, 4, seed) - 0.5) * 14.0
    columns = np.abs(np.sin((xx + wobble) * math.pi / 32.0)) ** 0.7 * 3.4
    split = np.abs(np.sin((xx + wobble * 0.6 + 9.0) * math.pi / 16.0)) ** 2 * 0.9
    strata = np.sin(yy * math.tau / 32.0 + value_noise(w, h, 4, 2, seed + 1) * 3.0) * 0.5
    rough = fbm(w, h, 4, 4, seed + 2, octaves=4) * 6.5
    return columns + split + strata + rough


CLIFF = 128


def cliff_body():
    w = h = CLIFF
    height = cliff_height(w, h, 41)
    rgb = tile_lit(height, CLIFF_PAL, strength=1.0, bias=-1.1)
    cracks = np.abs(fbm(w, h, 5, 5, 43, octaves=3) - 0.5) < 0.014
    rgb[cracks] = CLIFF_PAL[0]
    moss = fbm(w, h, 6, 6, 47, octaves=3) > 0.68
    rgb[moss] = rgb[moss] * 0.5 + np.array(MOSS) * 0.5
    return rgba(rgb)


def cliff_edge(left):
    w, h = 12, CLIFF
    height = cliff_height(CLIFF, h, 41)[:, :w] if left else cliff_height(CLIFF, h, 41)[:, -w:]
    xs = np.arange(w, dtype=float)
    roll = (1.0 - xs / (w - 1)) if left else xs / (w - 1)
    rgb = tile_lit(height, CLIFF_PAL, strength=1.0, bias=(roll * 1.6 - 1.1)[None, :] if left else (-roll * 1.6 - 1.2)[None, :])
    out = rgba(rgb)
    edge_col = 0 if left else w - 1
    out[:, edge_col, :3] = (30, 22, 30)
    return out


def grass_top(w=64, h=24, mat_row=6, seed=51):
    """Grass blades above the walking surface, the turf mat, and an overhang
    of hanging grass over whatever is below."""
    rng = np.random.default_rng(seed)
    out = np.zeros((h, w, 4), dtype=np.uint8)
    xs = np.arange(w, dtype=float)
    lip = mat_row + 7 + periodic(xs, w, [(2, 1.2), (5, 0.8), (11, 0.6)], seed)
    tex = value_noise(w, h, 16, 6, seed)
    dith = bayer(h, w)
    for x in range(w):
        bottom = int(round(lip[x]))
        for y in range(mat_row, bottom + 1):
            t = (y - mat_row) / max(1, bottom - mat_row)
            level = 5.2 - t * 4.2 + (tex[y, x] - 0.5) * 2.0 + (dith[y, x] - 0.5)
            out[y, x, :3] = GRASS_PAL[int(np.clip(level, 0, 6))]
            out[y, x, 3] = 255
        out[mat_row, x, :3] = GRASS_PAL[6] if x % 3 else GRASS_PAL[5]
        # Hanging strands.
        if rng.random() < 0.45 and h - bottom > 2:
            length = int(rng.integers(2, h - bottom))
            for y in range(bottom + 1, min(h, bottom + 1 + length)):
                fade = (y - bottom) / max(1, length)
                out[y, x, :3] = GRASS_PAL[2] if fade < 0.5 else GRASS_PAL[1]
                out[y, x, 3] = 255
        else:
            out[min(h - 1, bottom + 1), x, :3] = (58, 40, 34)
            out[min(h - 1, bottom + 1), x, 3] = 255
        for y in range(bottom + 1, min(h, bottom + 6)):
            if out[y, x, 3] == 0:
                out[y, x, :3] = (20, 14, 26)
                out[y, x, 3] = int(150 * (1 - (y - bottom - 1) / 5))
    # Blades above the mat.
    for _ in range(int(w * 0.9)):
        x = int(rng.integers(0, w))
        height = int(rng.integers(1, mat_row + 1))
        lean = rng.choice([-1, 0, 0, 1])
        for k in range(height):
            y = mat_row - 1 - k
            xx = (x + (lean if k > height // 2 else 0)) % w
            out[y, xx, :3] = GRASS_PAL[6] if k == height - 1 else GRASS_PAL[5 - min(2, k // 2)]
            out[y, xx, 3] = 255
    return out


def grass_cap(left, h=24, mat_row=6):
    """The rounded end of a grass top where a cliff drops away."""
    w = 16
    top = grass_top(64, h, mat_row, seed=52)[:, :w].copy()
    for x in range(w):
        edge = x if left else w - 1 - x
        drop = max(0, 4 - edge)  # curl the turf down over the edge
        if drop:
            top[: mat_row + drop, x, 3] = 0
            top[mat_row + drop, x, :3] = GRASS_PAL[5]
            top[mat_row + drop, x, 3] = 255
    col = 0 if left else w - 1
    opaque = top[:, col, 3] > 0
    top[opaque, col, :3] = (20, 44, 32)
    return top


def stone_body(w=48, h=48, seed=61):
    """Stacked boulders: rounded cells shaded from the top-left."""
    rng = np.random.default_rng(seed)
    pts = []
    for _ in range(9):
        pts.append((rng.uniform(0, w), rng.uniform(0, h)))
    yy, xx = np.mgrid[0:h, 0:w].astype(float)
    d1 = np.full((h, w), np.inf)
    d2 = np.full((h, w), np.inf)
    for px, py in pts:
        for ox in (-w, 0, w):
            for oy in (-h, 0, h):
                d = np.hypot(xx - px - ox, yy - py - oy)
                d2 = np.where(d < d1, d1, np.minimum(d2, d))
                d1 = np.minimum(d1, d)
    edge = d2 - d1
    height = np.sqrt(np.clip(edge, 0, 12)) * 2.2 + fbm(w, h, 4, 4, seed, octaves=3) * 2.0
    rgb = tile_lit(height, STONE_PAL, strength=1.1)
    seams = edge < 1.2
    rgb[seams] = STONE_PAL[0]
    moss = (fbm(w, h, 3, 3, seed + 3, octaves=3) > 0.62) & ~seams
    rgb[moss] = rgb[moss] * 0.45 + np.array(MOSS) * 0.55
    return rgba(rgb)


def stone_edge(left, w=8, h=48):
    body = stone_body()
    out = body[:, :w].copy() if left else body[:, -w:].copy()
    xs = np.arange(w)
    for x in xs:
        k = (1 - x / (w - 1)) if left else x / (w - 1)
        if left:
            out[:, x, :3] = np.minimum(255, out[:, x, :3] * (1 + 0.35 * k)).astype(np.uint8)
        else:
            out[:, x, :3] = (out[:, x, :3] * (1 - 0.45 * k)).astype(np.uint8)
    out[:, 0 if left else w - 1, :3] = (26, 26, 36)
    return out


STEEL_PAL = [(30, 34, 36), (50, 56, 54), (74, 82, 72), (100, 108, 92), (128, 136, 114), (160, 166, 140), (196, 200, 176)]


def steel_body(w=32, h=32):
    yy, xx = np.mgrid[0:h, 0:w].astype(float)
    bevel = np.minimum(np.minimum(xx, w - 1 - xx), np.minimum(yy, h - 1 - yy))
    height = np.clip(bevel, 0, 3) * 1.4 + fbm(w, h, 4, 4, 71, octaves=3) * 0.8
    rgb = tile_lit(height, STEEL_PAL, strength=1.0, bias=0.6)
    rgb[bevel < 0.5] = STEEL_PAL[0]
    # Rivets and rust streaks.
    for rx in (4, w - 5):
        for ry in (4, h - 5):
            rgb[ry, rx] = STEEL_PAL[6]
            rgb[ry + 1, rx] = STEEL_PAL[1]
    rust = (fbm(w, h, 4, 4, 73, octaves=3) > 0.62) & (bevel >= 1)
    rgb[rust] = rgb[rust] * 0.5 + np.array([150, 80, 40]) * 0.5
    # Stencilled number.
    for (sx, sy) in ((12, 14), (13, 14), (14, 14), (14, 15), (13, 16), (12, 17), (12, 18), (13, 18), (14, 18),
                     (17, 14), (18, 14), (19, 14), (19, 15), (18, 16), (19, 17), (17, 18), (18, 18), (19, 18)):
        rgb[sy, sx] = (214, 196, 120)
    return rgba(rgb)


def steel_top(w=32, h=8):
    out = np.zeros((h, w, 4), dtype=np.uint8)
    for x in range(w):
        stripe = ((x // 4) % 2) == 0
        for y in range(h):
            if y == 0:
                color = STEEL_PAL[6]
            elif y == 1:
                color = STEEL_PAL[4]
            elif y == h - 1:
                color = STEEL_PAL[0]
            else:
                diag = ((x + y) // 4) % 2 == 0
                color = (232, 190, 54) if diag else (36, 32, 30)
            out[y, x, :3] = color
            out[y, x, 3] = 255
    return out


def steel_edge(left, w=4, h=32):
    out = np.zeros((h, w, 4), dtype=np.uint8)
    for x in range(w):
        k = x if left else w - 1 - x
        color = [STEEL_PAL[0], STEEL_PAL[5], STEEL_PAL[4], STEEL_PAL[3]][k] if left else [STEEL_PAL[0], STEEL_PAL[1], STEEL_PAL[2], STEEL_PAL[2]][k]
        out[:, x, :3] = color
        out[:, x, 3] = 255
    return out


def ledge(w=64, h=26):
    """A one-way grassy ledge: blades, a 10px turf slab, roots underneath."""
    out = grass_top(w, 16, mat_row=6, seed=81)
    full = np.zeros((h, w, 4), dtype=np.uint8)
    full[:16] = out
    rng = np.random.default_rng(83)
    dith = bayer(h, w)
    for x in range(w):
        # Soil under the turf, then dangling roots and clods.
        for y in range(12, 16):
            if full[y, x, 3] == 0 or y >= 14:
                level = 3.2 - (y - 12) * 0.6 + dith[y, x] - 0.5
                full[y, x, :3] = CLIFF_PAL[int(np.clip(level, 0, 6))]
                full[y, x, 3] = 255
        drop = int(rng.integers(0, 10)) if rng.random() < 0.7 else 0
        for y in range(16, 16 + drop):
            if y < h:
                full[y, x, :3] = CLIFF_PAL[2] if (y - 16) < drop // 2 else CLIFF_PAL[1]
                full[y, x, 3] = 255
        if rng.random() < 0.15:
            for y in range(16, min(h, 16 + int(rng.integers(4, 10)))):
                full[y, x, :3] = (86, 64, 40)
                full[y, x, 3] = 255
    for x in range(w):
        col = full[:, x, 3] > 0
        ys = np.where(col)[0]
        if len(ys):
            full[ys.max(), x, :3] = CLIFF_PAL[0]
    return full


def ledge_end(left, h=26):
    w = 10
    body = ledge()
    out = body[:, :w].copy() if left else body[:, -w:].copy()
    for x in range(w):
        edge = x if left else w - 1 - x
        cut = max(0, 5 - edge)
        if cut:
            out[: 6 + cut // 2, x, 3] = 0
            out[16 + (5 - cut) :, x, 3] = 0
    col = 0 if left else w - 1
    opaque = out[:, col, 3] > 0
    out[opaque, col, :3] = (24, 30, 26)
    return out


BRIDGE_PAL = [(28, 30, 38), (48, 52, 62), (72, 78, 90), (104, 110, 122), (140, 146, 156), (184, 188, 196)]


def bridge(w=32, h=26):
    out = np.zeros((h, w, 4), dtype=np.uint8)

    def px(x, y, i):
        if 0 <= x < w and 0 <= y < h:
            out[y, x, :3] = BRIDGE_PAL[i]
            out[y, x, 3] = 255

    # Handrail: top rail plus posts.
    for x in range(w):
        px(x, 1, 4)
        px(x, 2, 2)
    for x in (0, 1, 16, 17):
        for y in range(1, 6):
            px(x, y, 3 if x % 2 == 0 else 1)
    # Deck: lit top edge, plates with rivets, shadowed lip.
    for x in range(w):
        px(x, 6, 5)
        px(x, 7, 4)
        for y in range(8, 14):
            px(x, y, 3 if (x // 8) % 2 == 0 else 2)
        px(x, 14, 1)
        px(x, 15, 0)
    for x in range(3, w, 8):
        px(x, 10, 5)
        px(x, 11, 1)
    # Truss underneath.
    for k in range(10):
        px(k * 16 // 10, 16 + k, 2)
        px(k * 16 // 10 + 1, 16 + k, 1)
        px(16 + k * 16 // 10, 25 - k, 2)
        px(16 + k * 16 // 10 + 1, 25 - k, 1)
    for x in range(w):
        px(x, 25, 1)
    for y in range(16, 26):
        px(0, y, 2)
        px(16, y, 2)
    return out


def bridge_end(w=8, h=26):
    """Anchor post with a warning lamp; used (mirrored) at both ends."""
    out = np.zeros((h, w, 4), dtype=np.uint8)
    for y in range(0, h):
        for x in range(2, 6):
            shade = [5, 4, 2, 1][x - 2]
            out[y, x, :3] = BRIDGE_PAL[shade]
            out[y, x, 3] = 255
    # Warning lamp on the post.
    out[0:2, 2:6, :3] = (255, 90, 60)
    out[0, 3:5, :3] = (255, 200, 170)
    for x in range(w):
        out[6, x, :3] = BRIDGE_PAL[5]
        out[6, x, 3] = 255
        for y in range(7, 15):
            out[y, x, :3] = BRIDGE_PAL[3]
            out[y, x, 3] = 255
        out[15, x, :3] = BRIDGE_PAL[0]
        out[15, x, 3] = 255
    return out


# -- props -------------------------------------------------------------------------------------

PROP = 64
PROP_NAMES = [
    "bush", "wide_bush", "fern", "sapling", "rocks", "sandbags", "sign", "drum",
    "grass", "flowers", "stump", "hedgehog", "ammo_crate", "banana", "flag", "boulder",
]


def props():
    leaf = Mat((58, 128, 62), lo=0.38, hi=1.3, rim=0.45)
    leaf_dark = Mat((40, 96, 58), lo=0.38, hi=1.3, rim=0.4)
    rib = Mat((60, 100, 50), lo=0.4, hi=1.2)
    trunk = Mat((112, 84, 60), lo=0.4, hi=1.3, rim=0.35)
    stone = Mat((120, 118, 124), lo=0.38, hi=1.3, rim=0.35)
    sand = Mat((176, 150, 104), lo=0.4, hi=1.25)
    wood = Mat((140, 100, 62), lo=0.4, hi=1.3)
    paint = Mat((214, 190, 60), lo=0.45, hi=1.2)
    red = Mat((190, 46, 40), lo=0.4, hi=1.3)
    steel = Mat((96, 104, 112), spec=0.6, shine=12, lo=0.38, hi=1.35)
    olive = Mat((92, 104, 66), lo=0.4, hi=1.3)
    petal = Mat((230, 70, 90), lo=0.45, hi=1.2)
    cream = Mat((230, 220, 196), lo=0.5, hi=1.15)
    nut = Mat((120, 92, 50), lo=0.4, hi=1.3)
    base = 62.0
    cells = []

    def cell(draw, seed):
        cv = Canvas(PROP, PROP)
        draw(cv, np.random.default_rng(seed))
        return cv.render()

    cells.append(cell(lambda cv, rng: [leaf_clump(cv, (32, base - 12), 18, 12, leaf, 0, rng, size=3.4, density=0.9),
                                       leaf_clump(cv, (32, base - 16), 12, 8, leaf, 1, rng, size=3.0, density=0.8)], 1))
    cells.append(cell(lambda cv, rng: [leaf_clump(cv, (32, base - 10), 28, 10, leaf_dark, 0, rng, size=3.4, density=0.8),
                                       leaf_clump(cv, (26, base - 14), 14, 8, leaf, 1, rng, size=3.0, density=0.8)], 2))

    def fern(cv, rng):
        for f in range(9):
            a = math.radians(-170 + f * 20 + rng.uniform(-6, 6))
            frond(cv, (32, base), a, rng.uniform(18, 26), rng.uniform(6, 12), leaf, rib, f % 2, rng, leaflet=5.0, width=1.1)
    cells.append(cell(fern, 3))

    def sapling(cv, rng):
        palm(cv, (32, base + 2), 40, 0.05, (trunk, trunk, leaf, rib, nut), 0, rng, scale=0.45, fronds=7)
    cells.append(cell(sapling, 4))

    def rocks(cv, rng):
        for cx, cy, r in ((24, base - 6, 9), (38, base - 5, 7), (31, base - 12, 7), (44, base - 3, 4)):
            cv.ellipse((cx, cy), r, r * 0.8, 0.0, stone, 0, rz=r * 0.8)
        cv.paint_capsule((20, base - 12), (28, base - 16), 1.4, leaf, only=[stone])
    cells.append(cell(rocks, 5))

    def sandbags(cv, rng):
        for row, count in ((0, 4), (1, 3), (2, 2)):
            for k in range(count):
                cx = 32 + (k - (count - 1) / 2) * 11
                cy = base - 4 - row * 7
                cv.ellipse((cx, cy), 6.4, 3.8, 0.0, sand, row, rz=3.5)
                cv.shade_capsule((cx - 1, cy - 3), (cx - 1, cy + 3), 0.5, -0.25, only=[sand])
    cells.append(cell(sandbags, 6))

    def sign(cv, rng):
        cv.box((32, base - 12), 1.4, 12, 0.0, wood, 0)
        cv.box((32, base - 26), 11, 7, -0.06, wood, 1, bevel=1.5)
        cv.paint_poly([(23, base - 31), (41, base - 32), (41, base - 30), (23, base - 29)], paint, only=[wood])
        cv.paint_poly([(23, base - 23), (41, base - 24), (41, base - 22), (23, base - 21)], paint, only=[wood])
        cv.ellipse((32, base - 27), 3.2, 2.8, 0.0, cream, 2, z=2.0)
        cv.paint_pixels([(31, base - 28), (33, base - 28)], Mat(colors=[(20, 16, 20), (30, 24, 30)]), only=[cream])
    cells.append(cell(sign, 7))

    def drum(cv, rng):
        cv.box((32, base - 11), 8, 11, 0.0, red, 0, cyl=False, bevel=3.0)
        for y in (base - 18, base - 5):
            cv.paint_capsule((24, y), (40, y), 0.8, steel, only=[red])
        cv.ellipse((32, base - 22), 8, 2.0, 0.0, steel, 1, z=2.0)
    cells.append(cell(drum, 8))

    def grass(cv, rng):
        for b in range(14):
            bx = 32 + rng.uniform(-12, 12)
            height = rng.uniform(10, 26)
            cv.poly([(bx - 1.8, base + 1), (bx + 1.8, base + 1), (bx + rng.uniform(-7, 7), base - height)], leaf, b % 3, puff=1.0)
    cells.append(cell(grass, 9))

    def flowers(cv, rng):
        leaf_clump(cv, (32, base - 10), 16, 10, leaf_dark, 0, rng, size=3.2, density=0.9)
        for _ in range(9):
            cx = 32 + rng.uniform(-13, 13)
            cy = base - 10 + rng.uniform(-9, 5)
            cv.ellipse((cx, cy), 2.0, 2.0, 0.0, petal, 2, z=4.0)
    cells.append(cell(flowers, 10))

    def stump(cv, rng):
        cv.box((32, base - 8), 8, 8, 0.0, trunk, 0, bevel=3.0)
        cv.ellipse((32, base - 16), 8, 2.4, 0.0, wood, 1, z=3.0)
        for root in (-1, 1):
            cv.capsule((32 + root * 6, base - 4), (32 + root * 12, base), 2.4, 1.4, trunk, 1)
    cells.append(cell(stump, 11))

    def hedgehog(cv, rng):
        c = (32, base - 10)
        for a in (0.6, -0.6, 1.57):
            d = (math.cos(a) * 13, math.sin(a) * 13)
            cv.box(c, 13, 1.6, a, steel, 0 if a == 1.57 else 1, bevel=0.8)
    cells.append(cell(hedgehog, 12))

    def ammo(cv, rng):
        cv.box((32, base - 7), 13, 7, 0.0, olive, 0, bevel=1.5)
        cv.box((32, base - 14), 13.5, 1.4, 0.0, olive, 1, bevel=0.6)
        cv.paint_poly([(22, base - 10), (30, base - 10), (30, base - 6), (22, base - 6)], paint, only=[olive])
        cv.box((24, base - 16), 2.5, 1.2, 0.0, steel, 2)
        cv.box((40, base - 16), 2.5, 1.2, 0.0, steel, 2)
    cells.append(cell(ammo, 13))

    def banana(cv, rng):
        cv.capsule((32, base), (32, base - 22), 2.6, 2.0, olive, 0)
        for k in range(6):
            a = math.radians(-160 + k * 28)
            tip = add((32, base - 22), (math.cos(a) * 20, math.sin(a) * 14 + 6))
            mid = add((32, base - 22), (math.cos(a) * 10, math.sin(a) * 10))
            cv.poly([(32, base - 22), add(mid, (-math.sin(a) * 4, math.cos(a) * 4)), tip, add(mid, (math.sin(a) * 4, -math.cos(a) * 4))], leaf, k % 2 + 1, puff=2.5)
            cv.shade_capsule((32, base - 22), tip, 0.5, -0.3, only=[leaf])
    cells.append(cell(banana, 14))

    def flag(cv, rng):
        cv.box((24, base - 22), 1.0, 22, 0.0, steel, 0)
        cv.poly([(25, base - 44), (46, base - 41), (44, base - 34), (25, base - 32)], red, 1, puff=1.5)
        cv.ellipse((33, base - 38), 3.0, 3.0, 0.0, cream, 2, z=2.0)
        cv.ellipse((33, base - 38), 1.4, 1.4, 0.0, red, 3, z=3.0)
    cells.append(cell(flag, 15))

    def boulder(cv, rng):
        cv.ellipse((32, base - 12), 17, 12.5, 0.1, stone, 0, rz=10)
        cv.paint_capsule((20, base - 20), (34, base - 24), 2.0, leaf, only=[stone])
        cv.shade_capsule((36, base - 14), (42, base - 6), 0.6, -0.35, only=[stone])
    cells.append(cell(boulder, 16))

    return [cells[:8], cells[8:]]
