"""Dogs, drones, turrets, the gunship, weapon capsules and pickup medals."""

import math

import numpy as np

from core import Canvas, Mat, add, blit, lerp_color, put

D = math.radians

# 5x7 glyphs for capsule and medal letters.
GLYPHS = {
    "M": [0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001],
    "S": [0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110],
    "L": [0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111],
    "F": [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000],
}
LETTERS = ["M", "S", "L", "F"]


def draw_glyph(img, letter, x, y, color, shadow=None):
    rows = GLYPHS[letter]
    for r, bits in enumerate(rows):
        for c in range(5):
            if bits & (1 << (4 - c)):
                if shadow is not None:
                    put(img, x + c + 1, y + r + 1, shadow)
                put(img, x + c, y + r, color)
    if shadow is not None:
        for r, bits in enumerate(rows):
            for c in range(5):
                if bits & (1 << (4 - c)):
                    put(img, x + c, y + r, color)


def overlay(img, mask, color, alpha):
    """Blend a flat colour over `mask` (semi-transparent glows and blurs)."""
    a = alpha / 255.0
    region = mask & (img[..., 3] > 0)
    img[region, :3] = (img[region, :3] * (1 - a) + np.array(color) * a).astype(np.uint8)
    empty = mask & (img[..., 3] == 0)
    img[empty, :3] = color
    img[empty, 3] = alpha


# -- attack dog ---------------------------------------------------------------------

DOG_W, DOG_H = 64, 48


def dog_frames():
    fur = Mat((54, 48, 54), lo=0.45, hi=1.9, rim=0.35)
    tan = Mat((176, 106, 56), lo=0.45, hi=1.25)
    collar = Mat((196, 40, 36))
    spike = Mat(colors=[(150, 150, 150), (210, 210, 210), (250, 250, 250)])
    eye = Mat(colors=[(255, 220, 80), (255, 250, 200)], emissive=True)
    nose = Mat(colors=[(16, 14, 18), (40, 36, 44)])
    frames = []
    ground = 33.0
    for i in range(8):
        ph = i / 8 * math.tau
        cv = Canvas(DOG_W, DOG_H)
        bob = -1.6 * math.sin(ph * 2 + 0.6)
        pitch = 0.10 * math.sin(ph)
        hip = (21.0, 21.0 + bob + pitch * 10)
        shoulder = (38.0, 20.0 + bob - pitch * 10)

        def leg(root, upper, lower, angle, bend, layer, front):
            knee = (root[0] + math.sin(angle) * upper, root[1] + math.cos(angle) * upper)
            a2 = angle + (bend if front else -bend)
            paw = (knee[0] + math.sin(a2) * lower, knee[1] + math.cos(a2) * lower)
            mat = fur
            cv.capsule(root, knee, 3.2 if not front else 2.8, 2.2, mat, layer)
            cv.capsule(knee, paw, 2.0, 1.6, tan, layer)
            cv.ellipse(add(paw, (1.0, 0.4)), 2.0, 1.4, 0.0, tan, layer, z=1.0)
            return paw

        # Rotary gallop: hind pair pushes while the front pair reaches.
        f_near = 0.75 * math.sin(ph)
        f_far = 0.75 * math.sin(ph - 0.5)
        h_near = 0.70 * math.sin(ph + math.pi)
        h_far = 0.70 * math.sin(ph + math.pi - 0.5)
        f_bend = lambda a: -0.2 - 0.9 * max(0.0, -math.cos(ph)) if a else 0.0  # noqa: E731
        leg(add(shoulder, (-1.0, 2.0)), 7.0, 7.5, f_far, 0.4 + 0.8 * max(0.0, math.cos(ph - 0.5)), 0, True)
        leg(add(hip, (-1.0, 2.0)), 7.5, 8.0, h_far - 0.3, 0.9 + 0.5 * max(0.0, math.sin(ph + 2.6)), 0, False)

        # Body: chest, waist, rump.
        cv.ellipse(add(shoulder, (-1.0, 1.0)), 7.6, 6.4, pitch, fur, 2, rz=5.0)
        cv.ellipse(add(hip, (1.0, 0.0)), 6.8, 5.4, pitch, fur, 2, rz=4.5)
        cv.capsule(add(hip, (2.0, 1.0)), add(shoulder, (-3.0, 2.0)), 4.6, 5.2, fur, 2)
        # Tan chest patch and belly tuck shading.
        cv.paint_capsule(add(shoulder, (3.0, 4.0)), add(shoulder, (5.0, 1.0)), 2.6, tan, only=[fur])
        cv.shade_capsule(add(hip, (5.0, 5.0)), add(shoulder, (-4.0, 6.0)), 1.4, -0.2, only=[fur])

        # Neck and head, head bobbing against the stride.
        head = add(shoulder, (8.5, -7.0 + 1.2 * math.sin(ph + 0.8)))
        cv.capsule(add(shoulder, (2.0, -2.0)), add(head, (-1.0, 1.0)), 3.6, 3.0, fur, 2)
        cv.ellipse(head, 4.4, 3.6, 0.1, fur, 3, rz=3.5)
        muzzle_end = add(head, (7.0, 2.2))
        cv.capsule(add(head, (2.0, 0.8)), muzzle_end, 2.6, 1.8, fur, 3)
        cv.paint_capsule(add(head, (2.5, 2.4)), add(muzzle_end, (0.0, 0.6)), 1.3, tan, only=[fur])
        jaw_open = 0.6 + 0.6 * max(0.0, math.sin(ph * 2))
        cv.capsule(add(head, (2.0, 2.6)), add(muzzle_end, (-1.0, 1.0 + jaw_open)), 1.4, 1.0, tan, 3, z=-1.0)
        cv.paint_pixels([add(muzzle_end, (0.4, -0.6))], nose, only=[fur])
        cv.paint_pixels([add(head, (1.6, -1.0))], eye, only=[fur])
        # Pointed ears, swept back.
        cv.poly([add(head, (-2.6, -2.0)), add(head, (-4.6, -8.6)), add(head, (0.2, -3.2))], fur, 3, z=2.0, puff=1.2)
        # Spiked collar.
        collar_c = add(shoulder, (4.0, -4.6))
        cv.paint_capsule(add(collar_c, (-1.4, -2.0)), add(collar_c, (1.4, 2.0)), 1.2, collar, only=[fur])
        cv.paint_pixels([add(collar_c, (-1.0, -1.6)), add(collar_c, (0.6, 0.8))], spike, only=[collar])
        # Docked tail.
        tail_tip = add(hip, (-8.0, -4.0 - 2.0 * math.sin(ph * 2)))
        cv.capsule(add(hip, (-5.0, -1.5)), tail_tip, 1.8, 1.2, fur, 1)

        leg(add(shoulder, (1.0, 3.0)), 7.0, 7.5, f_near, 0.4 + 0.8 * max(0.0, math.cos(ph)), 4, True)
        leg(add(hip, (0.0, 3.0)), 7.5, 8.0, h_near - 0.3, 0.9 + 0.5 * max(0.0, math.sin(ph + 3.1)), 4, False)
        img = cv.render()
        # Keep paws on the ground line: shift so the lowest opaque pixel sits on it.
        rows = np.where(img[..., 3].any(axis=1))[0]
        lift = 1.0 if i in (2, 3, 6, 7) else 0.0
        shift = int(round(ground + 1 - lift - (rows.max() + 1)))
        img = np.roll(img, shift, axis=0)
        if shift > 0:
            img[:shift] = 0
        elif shift < 0:
            img[shift:] = 0
        frames.append(img)
    return [frames]


# -- war drone ----------------------------------------------------------------------

DRONE_W, DRONE_H = 48, 40


def drone_frames():
    hull = Mat((96, 104, 116), spec=0.6, shine=12, rim=0.35, lo=0.36, hi=1.35)
    armor = Mat((150, 46, 44), spec=0.4, lo=0.4, hi=1.3)
    dark = Mat((48, 52, 60), spec=0.3, lo=0.45, hi=1.6)
    lens = Mat(colors=[(120, 10, 16), (210, 30, 30), (255, 90, 60), (255, 200, 150)], emissive=True)
    frames = []
    for i in range(8):
        cv = Canvas(DRONE_W, DRONE_H)
        c = (24.0, 21.0)
        # Rotor arms and housings.
        for side in (-1, 1):
            arm_end = add(c, (side * 13.0, -6.0))
            cv.capsule(add(c, (side * 4.0, -2.0)), arm_end, 1.6, 1.3, dark, 1)
            cv.box(arm_end, 3.2, 1.6, 0.0, hull, 2, bevel=1.0)
            cv.capsule(add(arm_end, (0.0, -1.0)), add(arm_end, (0.0, -3.0)), 0.9, 0.9, dark, 2)
        # Main hull with red armour plates.
        cv.ellipse(c, 10.0, 6.4, 0.0, hull, 3, rz=6.0)
        cv.ellipse(add(c, (-1.0, -3.0)), 7.4, 3.6, 0.0, armor, 3, z=2.0, rz=3.0)
        cv.box(add(c, (0.0, 6.0)), 5.0, 1.6, 0.0, dark, 2)
        # Chin cannon.
        cv.box(add(c, (5.0, 7.0)), 3.4, 0.9, 0.12, dark, 2, cyl=True)
        # Sensor eye at the front.
        cv.ellipse(add(c, (7.6, 1.0)), 2.6, 2.6, 0.0, lens, 4, z=4.0)
        img = cv.render()
        # Pulsing eye glow.
        glow = 0.5 + 0.5 * math.sin(i / 8 * math.tau)
        yy, xx = np.mgrid[0:DRONE_H, 0:DRONE_W]
        ex, ey = c[0] + 7.6, c[1] + 1.0
        dist = np.hypot(xx + 0.5 - ex, yy + 0.5 - ey)
        overlay(img, (dist > 2.4) & (dist < 3.6 + glow), (255, 80, 50), int(70 + 70 * glow))
        # Spinning rotor blades: edge-on lines that stretch and shrink, plus a blur.
        for side in (-1, 1):
            hub = add(c, (side * 13.0, -10.0))
            blur = (np.abs(yy + 0.5 - hub[1]) < 1.0) & (np.abs(xx + 0.5 - hub[0]) < 8.5)
            overlay(img, blur, (200, 210, 220), 70)
            angle = i / 8 * math.pi + (0.6 if side > 0 else 0.0)
            for blade in range(2):
                reach = 8.5 * math.cos(angle + blade * math.pi / 2)
                x0, x1 = sorted((hub[0], hub[0] + reach))
                for x in range(int(round(x0)), int(round(x1)) + 1):
                    put(img, x, hub[1], (40, 44, 52))
                put(img, hub[0], hub[1], (180, 186, 196))
        # Thruster flame under the hull.
        flame = [(255, 240, 180), (255, 170, 60), (220, 80, 30)]
        length = 2 + (i % 3)
        for k in range(length):
            put(img, c[0] - 1, c[1] + 9 + k, flame[min(k, 2)])
            put(img, c[0], c[1] + 9 + k, flame[min(k, 2)])
        frames.append(img)
    return [frames]


# -- wall turret --------------------------------------------------------------------

TURRET = 48


def turret_frames():
    steel = Mat((104, 112, 120), spec=0.5, shine=10, rim=0.3, lo=0.36, hi=1.35)
    plate = Mat((84, 92, 70), spec=0.3, lo=0.4, hi=1.4)
    dark = Mat((46, 50, 56), spec=0.3, lo=0.45, hi=1.6)
    hazard = Mat((226, 184, 48), lo=0.5, hi=1.2)
    gunmetal = Mat((70, 76, 88), spec=0.7, shine=14, rim=0.35, lo=0.4, hi=1.5)
    light = Mat(colors=[(90, 10, 10), (190, 30, 30), (255, 80, 60), (255, 190, 160)], emissive=True)
    light_off = Mat(colors=[(60, 16, 16), (90, 24, 24)], emissive=True)
    soot = Mat((58, 52, 50), lo=0.5, hi=1.3, dither=0.6)
    ember = Mat(colors=[(120, 30, 10), (220, 90, 20), (255, 190, 80)], emissive=True)

    base_y = 36.0  # surface the turret sits on

    def base(cv, wreck=False, lit=True):
        body = soot if wreck else plate
        cv.poly([(5, base_y), (43, base_y), (39, base_y - 11), (9, base_y - 11)], body, 0, puff=2.0)
        cv.box((24.0, base_y - 12.0), 15.0, 2.0, 0.0, soot if wreck else steel, 1, bevel=1.0)
        if not wreck:
            for k in range(5):
                x = 9 + k * 7
                cv.paint_poly([(x, base_y - 1), (x + 3, base_y - 1), (x + 6, base_y - 9), (x + 3, base_y - 9)], hazard, only=[plate])
            cv.paint_pixels([(8, base_y - 13), (40, base_y - 13), (12, base_y - 13), (36, base_y - 13)], dark, only=[steel])
            cv.ellipse((24.0, base_y - 4.5), 2.2, 2.2, 0.0, light if lit else light_off, 2, z=3.0)
        else:
            cv.ellipse((21.0, base_y - 14.0), 6.0, 3.0, 0.2, soot, 2, z=1.0)
            cv.box((30.0, base_y - 16.0), 5.0, 1.0, -0.7, soot, 2)

    rows = []
    idle = []
    for i in range(8):
        cv = Canvas(TURRET, TURRET)
        base(cv, lit=i in (0, 1, 2, 4))
        img = cv.render()
        if i in (0, 4):
            yy, xx = np.mgrid[0:TURRET, 0:TURRET]
            dist = np.hypot(xx + 0.5 - 24.0, yy + 0.5 - (base_y - 4.5))
            overlay(img, (dist > 2.2) & (dist < 4.5), (255, 70, 50), 90)
        idle.append(img)
    rows.append(idle)

    guns = []
    pivot = (24.0, 22.0)
    for k in range(16):
        angle = k * math.tau / 16
        d = (math.cos(angle), -math.sin(angle))
        rot = math.atan2(d[1], d[0])
        cv = Canvas(TURRET, TURRET)
        cv.ellipse(pivot, 7.6, 6.8, 0.0, gunmetal, 1, rz=6.5)
        cv.box(add(pivot, (0.0, 4.5)), 7.0, 1.6, 0.0, dark, 1, z=-2.0)
        p = (-d[1], d[0])
        for side in (-1.6, 1.6):
            start = add(add(pivot, d, 4.0), p, side)
            cv.box(add(start, d, 6.5), 6.5, 1.15, rot, steel, 2, cyl=True)
        cv.box(add(pivot, d, 4.5), 2.4, 3.2, rot, dark, 2, z=1.0)
        cv.box(add(pivot, d, 16.2), 1.0, 3.0, rot, dark, 2, z=1.2)
        # Vision slit on the dome.
        img = cv.render()
        slit = add(pivot, (2.0 * d[0], -2.6))
        for x in range(-2, 2):
            put(img, slit[0] + x, slit[1], (255, 90, 60))
        guns.append(img)
    rows.append(guns[:8])
    rows.append(guns[8:])

    wreck = []
    for i in range(8):
        cv = Canvas(TURRET, TURRET)
        base(cv, wreck=True)
        cv.ellipse((22.0, base_y - 12.0), 2.0, 1.4, 0.0, ember if i % 2 == 0 else soot, 3, z=3.0)
        img = cv.render()
        # Rising smoke puffs.
        rng = np.random.default_rng(5)
        yy, xx = np.mgrid[0:TURRET, 0:TURRET]
        for puff in range(4):
            t = ((i / 8.0) + puff / 4.0) % 1.0
            px = 22.0 + 4.0 * math.sin(t * 5.0 + puff) + rng.uniform(-1, 1)
            py = base_y - 16.0 - t * 22.0
            r = 2.0 + t * 4.0
            dist = np.hypot(xx + 0.5 - px, yy + 0.5 - py)
            shade = lerp_color((70, 66, 64), (120, 116, 112), t)
            overlay(img, dist < r, shade, int(200 * (1.0 - t)))
        wreck.append(img)
    rows.append(wreck)
    return rows


# -- gunship -------------------------------------------------------------------------

HELI_W, HELI_H = 160, 64
ROTOR_W, ROTOR_H = 176, 16


def gunship_frames():
    rows = []
    for damaged in (False, True):
        row = []
        for i in range(8):
            row.append(_gunship(i, damaged))
        rows.append(row)
    return rows


def _gunship(i, damaged):
    olive = Mat((84, 98, 66) if not damaged else (60, 64, 54), spec=0.35, shine=10, rim=0.3, lo=0.36, hi=1.32, dither=0.35)
    belly = Mat((120, 128, 104) if not damaged else (78, 76, 70), lo=0.4, hi=1.25, dither=0.35)
    dark = Mat((44, 48, 44), spec=0.3, lo=0.45, hi=1.6)
    steel = Mat((120, 126, 134), spec=0.6, shine=12, lo=0.4, hi=1.35)
    glass = Mat(colors=[(24, 46, 70), (40, 88, 120), (70, 140, 170), (150, 210, 230), (230, 250, 255)],
                spec=1.2, shine=24, rim=0.4, amb=0.1, diff=0.55)
    red = Mat((176, 40, 38), lo=0.4, hi=1.3)
    cream = Mat((232, 220, 196))
    soot = Mat((40, 36, 34), lo=0.5, hi=1.4, dither=0.8)

    cv = Canvas(HELI_W, HELI_H)
    # Tail boom and fin (tail points right; the gunship faces left).
    cv.capsule((98.0, 33.0), (146.0, 27.0), 7.0, 3.4, olive, 1)
    cv.poly([(140, 27), (150, 8), (157, 8), (154, 30)], olive, 1, z=2.0, puff=2.0)
    cv.poly([(136, 32), (152, 31), (150, 36), (138, 36)], olive, 1, z=1.0, puff=1.5)
    # Main fuselage.
    cv.ellipse((72.0, 34.0), 40.0, 14.0, 0.0, olive, 2, rz=12.0)
    cv.ellipse((70.0, 42.0), 34.0, 7.0, 0.0, belly, 2, z=1.0, rz=6.0)
    # Engine housing and rotor mast.
    cv.box((82.0, 20.0), 16.0, 4.6, 0.0, olive, 3, bevel=2.0)
    cv.box((98.0, 21.0), 4.0, 3.0, 0.0, dark, 3, bevel=1.0)
    cv.box((80.0, 12.0), 2.0, 4.0, 0.0, steel, 3, cyl=False)
    cv.box((80.0, 8.0), 5.0, 1.4, 0.0, dark, 3)
    # Tandem cockpit canopy.
    cv.ellipse((46.0, 27.0), 17.0, 8.6, -0.08, glass, 4, z=4.0, rz=8.0)
    cv.box((46.0, 27.0), 0.9, 8.0, 0.15, dark, 4, z=14.0)
    # Nose and chin gun.
    cv.ellipse((30.0, 38.0), 9.0, 7.0, 0.0, olive, 3, rz=6.0)
    cv.ellipse((34.0, 47.0), 4.6, 4.2, 0.0, dark, 4, rz=4.0)
    gun_rot = math.pi + 0.18
    cv.box((24.0, 49.0), 8.0, 1.1, gun_rot, steel, 4, z=2.0, cyl=True)
    # Stub wing with rocket pods.
    cv.box((82.0, 42.0), 14.0, 2.2, 0.06, olive, 5, bevel=1.4)
    for x in (72.0, 90.0):
        cv.box((x, 48.0), 7.0, 2.8, 0.0, dark, 6, cyl=True)
        cv.ellipse((x - 7.0, 48.0), 1.6, 2.4, 0.0, red, 6, z=3.0)
    # Skids.
    cv.capsule((52.0, 58.0), (100.0, 58.0), 1.3, 1.3, dark, 1)
    for x in (62.0, 92.0):
        cv.capsule((x, 47.0), (x - 3.0, 58.0), 1.1, 1.1, dark, 1)
    # Red Falks roundel on the boom.
    cv.paint_poly([(112, 26), (124, 25), (124, 36), (112, 37)], red, only=[olive])
    cv.paint_poly([(115, 28), (121, 28), (121, 34), (115, 34)], cream, only=[red])
    cv.paint_poly([(117, 30), (119, 30), (119, 32), (117, 32)], red, only=[cream])
    # Panel lines.
    for x in (60.0, 88.0, 104.0):
        cv.shade_capsule((x, 24.0), (x, 44.0), 0.5, -0.25, only=[olive, belly])
    if damaged:
        for cx, cy, r in ((66, 36, 4), (96, 30, 3), (122, 30, 3), (48, 26, 3)):
            cv.paint_capsule((cx, cy), (cx + 1, cy + 1), r, soot, only=[olive, belly, glass])

    img = cv.render()

    # Tail rotor: a spinning blade plus blur disc.
    hub = (153.0, 18.0)
    yy, xx = np.mgrid[0:HELI_H, 0:HELI_W]
    dist = np.hypot(xx + 0.5 - hub[0], yy + 0.5 - hub[1])
    overlay(img, dist < 8.0, (180, 186, 176), 60)
    angle = i / 8 * math.pi
    for blade in (0.0, math.pi / 2):
        for s in np.linspace(-8, 8, 33):
            put(img, hub[0] + math.cos(angle + blade) * s, hub[1] + math.sin(angle + blade) * s, (36, 40, 36))
    put(img, hub[0], hub[1], (200, 204, 200))
    # Exhaust shimmer and navigation lights.
    heat = [(255, 200, 120), (255, 140, 60), (200, 70, 30)]
    for k in range(3 + i % 2):
        put(img, 103 + k, 20 + (i + k) % 2, heat[min(k, 2)])
    if not damaged:
        if i < 4:
            put(img, 154, 8, (255, 60, 50))
            put(img, 155, 8, (255, 140, 120))
        else:
            put(img, 96, 43, (80, 255, 120))
    else:
        # Flames licking out of the engine and a hull breach.
        flame_cols = [(255, 240, 160), (255, 180, 60), (240, 100, 30), (150, 40, 20)]
        rng = np.random.default_rng(100 + i)
        for _ in range(26):
            fx = 84 + rng.normal(0, 4.5)
            fy = 16 - abs(rng.normal(0, 4.0)) - (i % 4)
            put(img, fx, fy, flame_cols[rng.integers(0, 4)])
        for _ in range(14):
            fx = 66 + rng.normal(0, 2.5)
            fy = 36 + rng.normal(0, 2.0)
            put(img, fx, fy, flame_cols[rng.integers(0, 3)])
    return img


def rotor_frames():
    frames = []
    for i in range(8):
        img = np.zeros((ROTOR_H, ROTOR_W, 4), dtype=np.uint8)
        cy = 8
        cx = ROTOR_W / 2
        yy, xx = np.mgrid[0:ROTOR_H, 0:ROTOR_W]
        blur = (np.abs(yy + 0.5 - cy) < 1.5) & (np.abs(xx + 0.5 - cx) < 86)
        overlay(img, blur, (150, 158, 150), 70)
        angle = i / 8 * (math.pi / 2)
        for blade in range(4):
            reach = 86 * math.cos(angle + blade * math.pi / 2)
            x0, x1 = sorted((cx, cx + reach))
            for x in range(int(round(x0)), int(round(x1)) + 1):
                put(img, x, cy, (34, 38, 36))
                if abs(x - cx) > 6:
                    put(img, x, cy - 1, (70, 76, 72))
        for x in range(int(cx) - 4, int(cx) + 5):
            put(img, x, cy - 2, (60, 64, 62))
            put(img, x, cy - 1, (110, 116, 112))
        frames.append(img)
    return [frames]


# -- weapon capsule ------------------------------------------------------------------

POD_W, POD_H = 40, 32


def pod_frames():
    shell = Mat((196, 204, 214), spec=0.8, shine=16, rim=0.35, lo=0.36, hi=1.2)
    band = Mat((200, 44, 40), spec=0.4, lo=0.4, hi=1.25)
    wing = Mat((226, 200, 120), spec=0.5, lo=0.4, hi=1.25)
    wing_dark = Mat((170, 110, 50), lo=0.4, hi=1.3)
    rows = []
    for letter in LETTERS:
        row = []
        for i in range(8):
            flap = math.sin(i / 8 * math.tau)
            cv = Canvas(POD_W, POD_H)
            c = (20.0, 17.0)
            # Wings behind, flapping.
            for side, layer in ((-1, 0), (1, 3)):
                tip_y = c[1] - 10.0 * flap - 1.0
                root = add(c, (side * 4.0, -2.0))
                tip = (c[0] + side * 18.0, tip_y)
                mid = (c[0] + side * 11.0, (c[1] + tip_y) / 2.0 - 2.0)
                pts = [root, mid, tip, (c[0] + side * 15.0, tip_y + 4.0), (c[0] + side * 8.0, c[1] + 2.0)]
                cv.poly(pts, wing if side > 0 else wing_dark, layer, puff=2.0)
            cv.ellipse(c, 9.0, 7.0, 0.0, shell, 2, rz=6.0)
            cv.paint_poly([(c[0] - 9.0, c[1] - 1.5), (c[0] - 5.0, c[1] - 1.5), (c[0] - 5.0, c[1] + 1.5), (c[0] - 9.0, c[1] + 1.5)], band, only=[shell])
            cv.paint_poly([(c[0] + 5.0, c[1] - 1.5), (c[0] + 9.0, c[1] - 1.5), (c[0] + 9.0, c[1] + 1.5), (c[0] + 5.0, c[1] + 1.5)], band, only=[shell])
            img = cv.render()
            draw_glyph(img, letter, int(c[0]) - 2, int(c[1]) - 3, (200, 40, 36))
            row.append(img)
        rows.append(row)
    return rows


# -- weapon medal ---------------------------------------------------------------------

ICON = 32


def pickup_frames():
    gold = Mat((228, 182, 64), spec=0.9, shine=16, rim=0.35, lo=0.36, hi=1.2)
    red = Mat((196, 34, 38), spec=0.5, lo=0.4, hi=1.25)
    feather = Mat((206, 70, 52), lo=0.4, hi=1.3)
    rows = []
    for letter in LETTERS:
        row = []
        for i in range(8):
            cv = Canvas(ICON, ICON)
            c = (16.0, 15.0)
            spread = 1.0 + 0.6 * math.sin(i / 8 * math.tau)
            for side in (-1, 1):
                for k in range(3):
                    root = add(c, (side * 5.0, -1.0 + k * 3.0))
                    tip = add(c, (side * (12.0 + spread - k * 1.4), -4.0 + k * 3.6 - spread * 0.6))
                    cv.capsule(root, tip, 2.0 - k * 0.3, 1.0, feather, 0)
            # Shield badge.
            shield = [(c[0] - 7, c[1] - 8), (c[0] + 7, c[1] - 8), (c[0] + 7, c[1] + 2), (c[0], c[1] + 9), (c[0] - 7, c[1] + 2)]
            cv.poly(shield, gold, 1, puff=2.5)
            inner = [(c[0] - 5, c[1] - 6), (c[0] + 5, c[1] - 6), (c[0] + 5, c[1] + 1.5), (c[0], c[1] + 6.5), (c[0] - 5, c[1] + 1.5)]
            cv.poly(inner, red, 2, z=1.0, puff=1.5)
            img = cv.render()
            draw_glyph(img, letter, int(c[0]) - 2, int(c[1]) - 4, (255, 236, 170), shadow=(110, 16, 20))
            # A glint sweeping across the badge.
            sweep = -10 + i * 4
            for y in range(int(c[1]) - 8, int(c[1]) + 9):
                for w in range(2):
                    x = int(c[0] + sweep + (y - c[1]) * 0.5) + w
                    if 0 <= x < ICON and img[y, x, 3] > 0:
                        img[y, x, :3] = np.minimum(255, img[y, x, :3].astype(int) + 90)
            row.append(img)
        rows.append(row)
    return rows
