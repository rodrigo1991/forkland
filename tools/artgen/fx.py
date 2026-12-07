"""Bullets, beams, missiles, explosions, sparks and muzzle flashes.

Projectiles point right (+x) and are centred in their cell; the game rotates
them to their velocity.
"""

import math

import numpy as np

from core import BAYER4, Canvas, Mat, fbm, lerp_color, put

PROJ = 32
EXPLO = 64
SPARK = 16


def _glow(img, cx, cy, radius, color, strength=1.0, stretch=1.0):
    """Additive-looking soft halo written into empty or lit pixels."""
    h, w = img.shape[:2]
    yy, xx = np.mgrid[0:h, 0:w]
    dist = np.hypot((xx + 0.5 - cx) / stretch, yy + 0.5 - cy) / radius
    a = np.clip(1.0 - dist, 0.0, 1.0) ** 1.6 * strength
    alpha = (a * 255).astype(int)
    empty = (img[..., 3] == 0) & (alpha > 10)
    img[empty, :3] = color
    img[empty, 3] = np.clip(alpha[empty], 0, 255)
    return img


def _ball(img, cx, cy, r, colors):
    """A banded energy ball: colors go from rim to core."""
    h, w = img.shape[:2]
    yy, xx = np.mgrid[0:h, 0:w]
    dist = np.hypot(xx + 0.5 - cx, yy + 0.5 - cy)
    for k, color in enumerate(colors):
        radius = r * (1.0 - k / len(colors))
        mask = dist <= radius
        img[mask, :3] = color
        img[mask, 3] = 255


def projectile_frames():
    rows = []
    c = PROJ / 2.0

    # Rifle round.
    row = []
    for i in range(8):
        img = np.zeros((PROJ, PROJ, 4), dtype=np.uint8)
        pulse = 0.6 + 0.4 * math.sin(i / 8 * math.tau)
        for x in range(-5, 3):
            t = (x + 5) / 7.0
            put(img, c + x, c - 1, lerp_color((230, 110, 40), (255, 250, 220), t))
            put(img, c + x, c, lerp_color((200, 80, 30), (255, 236, 150), t))
        put(img, c + 3, c - 1, (255, 255, 255))
        put(img, c + 3, c, (255, 255, 240))
        _glow(img, c, c - 0.5, 6.0, (255, 210, 120), 0.55 * pulse, stretch=1.6)
        row.append(img)
    rows.append(row)

    # Machine-gun tracer.
    row = []
    for i in range(8):
        img = np.zeros((PROJ, PROJ, 4), dtype=np.uint8)
        length = 9 + (i % 2)
        for x in range(-length, 3):
            t = (x + length) / (length + 2)
            put(img, c + x, c, lerp_color((180, 60, 20), (255, 248, 200), t))
            if t > 0.4:
                put(img, c + x, c - 1, lerp_color((230, 120, 40), (255, 255, 230), t))
        _glow(img, c, c - 0.5, 7.0, (255, 190, 90), 0.5 + 0.2 * (i % 2), stretch=2.0)
        row.append(img)
    rows.append(row)

    # Spread shot: a hot red ball.
    row = []
    for i in range(8):
        img = np.zeros((PROJ, PROJ, 4), dtype=np.uint8)
        r = 4.2 + 0.6 * math.sin(i / 8 * math.tau)
        _ball(img, c, c, r, [(150, 20, 24), (230, 40, 36), (255, 110, 70), (255, 220, 180), (255, 255, 255)])
        a = i / 8 * math.tau
        put(img, c + math.cos(a) * r * 0.5 - 0.5, c - math.sin(a) * r * 0.5 - 0.5, (255, 255, 255))
        _glow(img, c, c, r + 4.0, (255, 80, 60), 0.5)
        row.append(img)
    rows.append(row)

    # Laser beam segment.
    row = []
    for i in range(8):
        img = np.zeros((PROJ, PROJ, 4), dtype=np.uint8)
        for x in range(-13, 14):
            wave = math.sin((x + i * 3) * 0.7)
            edge = (60, 200, 255) if wave > 0 else (40, 150, 230)
            put(img, c + x, c - 2, edge)
            put(img, c + x, c - 1, (190, 250, 255))
            put(img, c + x, c, (255, 255, 255))
            put(img, c + x, c + 1, (150, 236, 255) if wave > -0.3 else (90, 210, 255))
        for x in (-14, 14):
            put(img, c + x, c - 1, (120, 230, 255))
            put(img, c + x, c, (120, 230, 255))
        _glow(img, c, c - 0.5, 6.0, (80, 220, 255), 0.6, stretch=3.0)
        row.append(img)
    rows.append(row)

    # Chase missile with a flickering exhaust.
    body = Mat((176, 184, 194), spec=0.7, shine=12, lo=0.4, hi=1.25)
    tip = Mat((210, 50, 40), spec=0.5, lo=0.4, hi=1.25)
    fin = Mat((90, 96, 108), lo=0.45, hi=1.4)
    row = []
    for i in range(8):
        cv = Canvas(PROJ, PROJ)
        cv.box((c + 1.0, c), 5.5, 2.0, 0.0, body, 1, cyl=True)
        cv.ellipse((c + 6.5, c), 2.6, 2.0, 0.0, tip, 1, z=1.0)
        cv.poly([(c - 4.5, c - 1), (c - 7.5, c - 4.5), (c - 3, c - 1.5)], fin, 2, puff=1.0)
        cv.poly([(c - 4.5, c + 1), (c - 7.5, c + 4.5), (c - 3, c + 1.5)], fin, 0, puff=1.0)
        img = cv.render()
        flame = [(255, 255, 220), (255, 220, 120), (255, 150, 50), (220, 70, 30)]
        length = 4 + (i * 3) % 4
        for k in range(length):
            color = flame[min(3, k * 4 // length)]
            put(img, c - 6 - k, c, color)
            if k < length - 2:
                put(img, c - 6 - k, c - 1, color)
        _glow(img, c - 8, c - 0.5, 5.0, (255, 160, 60), 0.5)
        row.append(img)
    rows.append(row)

    # Enemy bullet: pink-white pulse.
    row = []
    for i in range(8):
        img = np.zeros((PROJ, PROJ, 4), dtype=np.uint8)
        r = 2.9 + 0.5 * math.sin(i / 8 * math.tau)
        _ball(img, c, c, r, [(190, 30, 60), (255, 110, 130), (255, 220, 230), (255, 255, 255)])
        _glow(img, c, c, r + 3.5, (255, 90, 110), 0.55)
        row.append(img)
    rows.append(row)

    # Gunship bomb with a blinking arming light.
    shell = Mat((70, 74, 66), spec=0.6, shine=12, lo=0.45, hi=1.4)
    band = Mat((214, 180, 60), lo=0.45, hi=1.2)
    light_on = Mat(colors=[(255, 60, 40), (255, 180, 150)], emissive=True)
    light_off = Mat(colors=[(110, 20, 20), (150, 30, 30)], emissive=True)
    row = []
    for i in range(8):
        cv = Canvas(PROJ, PROJ)
        cv.ellipse((c + 1.0, c), 7.0, 4.2, 0.0, shell, 1, rz=4.0)
        cv.paint_poly([(c - 2, c - 5), (c, c - 5), (c, c + 5), (c - 2, c + 5)], band, only=[shell])
        cv.poly([(c - 5, c - 2), (c - 10, c - 6), (c - 9, c), (c - 10, c + 6), (c - 5, c + 2)], shell, 0, puff=1.0)
        cv.ellipse((c + 7.0, c - 0.5), 1.3, 1.3, 0.0, light_on if i % 4 < 2 else light_off, 2, z=2.0)
        img = cv.render()
        if i % 4 < 2:
            _glow(img, c + 7, c - 0.5, 5.0, (255, 80, 60), 0.6)
        row.append(img)
    rows.append(row)

    # Gunship cannon shell: an orange plasma ball.
    row = []
    for i in range(8):
        img = np.zeros((PROJ, PROJ, 4), dtype=np.uint8)
        r = 3.4 + 0.5 * math.sin(i / 8 * math.tau * 2)
        _ball(img, c, c, r, [(200, 70, 20), (255, 140, 40), (255, 210, 110), (255, 250, 220)])
        _glow(img, c, c, r + 4.0, (255, 140, 50), 0.55)
        row.append(img)
    rows.append(row)
    return rows


# -- explosion -----------------------------------------------------------------------

FIRE = [
    (255, 255, 236),
    (255, 240, 160),
    (255, 206, 88),
    (250, 150, 50),
    (226, 88, 36),
    (170, 46, 30),
    (104, 30, 28),
]
SMOKE = [(56, 50, 52), (84, 78, 78), (116, 110, 108), (146, 140, 136)]


def explosion_frames():
    frames = []
    count = 16
    noise = fbm(EXPLO, EXPLO, 4, 4, seed=7, octaves=4)
    noise2 = fbm(EXPLO, EXPLO, 6, 6, seed=21, octaves=3)
    yy, xx = np.mgrid[0:EXPLO, 0:EXPLO].astype(float)
    rng = np.random.default_rng(3)
    puffs = [(rng.uniform(-8, 8), rng.uniform(-6, 6), rng.uniform(0.6, 1.0)) for _ in range(7)]
    puffs.insert(0, (0.0, 0.0, 1.15))
    c = EXPLO / 2.0
    for i in range(count):
        t = i / (count - 1)
        img = np.zeros((EXPLO, EXPLO, 4), dtype=np.uint8)
        grow = 1.0 - (1.0 - min(1.0, t * 2.2)) ** 2
        radius = 6.0 + 16.5 * grow
        rise = t * t * 10.0
        density = np.full((EXPLO, EXPLO), -1.0)
        for ox, oy, scale in puffs:
            px = c + ox * grow * 1.3
            py = c + oy * grow * 1.3 - rise
            r = radius * scale * (0.7 + 0.3 * grow)
            dist = np.hypot(xx + 0.5 - px, yy + 0.5 - py) / max(r, 1e-3)
            density = np.maximum(density, 1.0 - dist)
        density = density + (noise - 0.5) * 0.55 + (noise2 - 0.5) * 0.25 * t
        heat = density * (1.25 - t * 1.25) + (noise2 - 0.5) * 0.25
        fade = 1.0 - max(0.0, (t - 0.55) / 0.45)
        bayer = BAYER4[yy.astype(int) % 4, xx.astype(int) % 4]
        visible = density > (0.08 + (1.0 - fade) * 0.6 * bayer)
        for k, color in enumerate(FIRE):
            lo = 0.62 - k * 0.1
            sel = visible & (heat >= lo) & (img[..., 3] == 0)
            img[sel, :3] = color
            img[sel, 3] = 255
        rest = visible & (img[..., 3] == 0)
        shade = np.clip((density * 2.2 + (noise - 0.5)) * len(SMOKE), 0, len(SMOKE) - 1).astype(int)
        for k, color in enumerate(SMOKE):
            sel = rest & (shade == k)
            img[sel, :3] = color
            img[sel, 3] = 255
        if i == 0:
            # Initial flash: a bright star.
            for a in range(8):
                ang = a * math.pi / 4
                for s in range(13):
                    put(img, c + math.cos(ang) * s, c + math.sin(ang) * s, FIRE[0] if s < 8 else FIRE[2])
        frames.append(img)
    return [frames[:8], frames[8:]]


# -- sparks, muzzle flashes, embers ----------------------------------------------------


def spark_frames():
    c = SPARK / 2.0
    impact = []
    for i in range(8):
        img = np.zeros((SPARK, SPARK, 4), dtype=np.uint8)
        t = i / 7
        reach = 2 + 5 * math.sqrt(t)
        core = max(0.0, 3.0 * (1 - t * 1.4))
        for a in range(8):
            ang = a * math.pi / 4 + (0.39 if a % 2 else 0.0)
            length = reach * (1.0 if a % 2 == 0 else 0.6)
            for s in np.linspace(max(0.0, reach * 0.45), length, 6):
                put(img, c + math.cos(ang) * s - 0.5, c + math.sin(ang) * s - 0.5,
                    lerp_color((255, 240, 170), (240, 110, 40), t))
        if core > 0:
            _ball(img, c, c, core, [(255, 200, 90), (255, 250, 220)])
        impact.append(img)

    muzzle = []
    for i in range(8):
        img = np.zeros((SPARK, SPARK, 4), dtype=np.uint8)
        length = 5 + (i % 3) * 1.5
        spread = 2 + (i % 2)
        pts = []
        for y in range(-spread, spread + 1):
            for x in range(0, int(length) + 1):
                if abs(y) <= spread * (1 - x / (length + 1)) + 0.5:
                    pts.append((x, y))
        for x, y in pts:
            heat = 1 - (x / (length + 1)) - abs(y) * 0.15
            put(img, 2 + x, c + y - 0.5, lerp_color((246, 120, 40), (255, 255, 230), heat))
        for a in (-0.8, 0.8):
            for s in range(2, 5 + i % 2):
                put(img, 2 + math.cos(a) * s, c - 0.5 + math.sin(a) * s, (255, 210, 110))
        _ball(img, 3, c - 0.5, 2.4, [(255, 220, 120), (255, 255, 240)])
        muzzle.append(img)

    embers = []
    for i in range(8):
        img = np.zeros((SPARK, SPARK, 4), dtype=np.uint8)
        flick = [3.0, 2.6, 3.2, 2.2, 2.8, 2.0, 2.6, 1.6][i]
        _ball(img, c, c, flick, [(230, 90, 30), (255, 180, 60), (255, 246, 200)])
        embers.append(img)
    return [impact, muzzle, embers]
