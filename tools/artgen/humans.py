"""Commandos and Red Falks infantry, posed on a small skeleton.

All figures face right. Legs use forward kinematics (thigh / knee / foot
angles measured from straight down, positive = forward), arms use two-bone IK
to reach the rifle they hold. Cells are 64x64 with the sprite centre at
(32, 32) matching the entity's physics centre in game.
"""

import math

from core import Canvas, Mat, add, put_if_opaque, rotate_point, two_bone_ik

CELL = 64
CENTER = (32.0, 32.0)

# Rifle muzzle per aim, in game units relative to the sprite centre (x right,
# y up, facing right). src/player.rs mirrors this table so bullets leave the
# barrel tip.
MUZZLE = {
    "fwd": (22.0, 9.0),
    "diag_up": (17.0, 21.0),
    "up": (6.0, 27.0),
    "diag_down": (17.0, -3.0),
    "down": (4.0, -12.0),
}
AIM_DIR = {
    "fwd": (1.0, 0.0),
    "diag_up": (math.sqrt(0.5), -math.sqrt(0.5)),
    "up": (0.0, -1.0),
    "diag_down": (math.sqrt(0.5), math.sqrt(0.5)),
    "down": (0.0, 1.0),
}


def muzzle_px(aim):
    x, y = MUZZLE[aim]
    return (CENTER[0] + x, CENTER[1] - y)


def norm(v):
    length = math.hypot(v[0], v[1]) or 1.0
    return (v[0] / length, v[1] / length)


def perp(v):
    """`v` turned 90 degrees clockwise on screen (rifle "down" side)."""
    return (-v[1], v[0])


class Style:
    def __init__(self, **kw):
        # Proportions (pixels).
        self.head_r = 4.8
        self.neck = 1.4
        self.torso = 13.5
        self.thigh = 10.0
        self.shin = 9.5
        self.foot = 3.6
        self.sole = 2.4
        self.upper_arm = 8.0
        self.forearm = 7.6
        self.chest_rx = 6.2
        self.chest_ry = 6.6
        self.belly_rx = 5.2
        self.belly_ry = 5.4
        self.thigh_r = (3.7, 3.0)
        self.shin_r = (3.0, 2.5)
        self.arm_r = (2.7, 2.3)
        self.fore_r = (2.4, 2.1)
        self.hand_r = 1.9
        self.boot_r = 2.6
        # Look.
        self.skin = None
        self.hair = None
        self.band = None
        self.shirt = None
        self.vest = None
        self.helmet = None
        self.beret = None
        self.pants = None
        self.boots = None
        self.belt = None
        self.strap = None
        self.brass = None
        self.gloves = None
        self.gun = None
        self.gun_dark = None
        self.gun_light = None
        self.eye = Mat(colors=[(18, 14, 22), (30, 24, 34)])
        self.gun_kind = "rifle"
        self.bandana_tails = True
        self.shirtless = True
        self.ground = 52.0
        for key, value in kw.items():
            setattr(self, key, value)

    def stand_hip(self):
        return self.ground - self.thigh - self.shin - self.sole


# -- skeleton -------------------------------------------------------------------


def leg_chain(hip, thigh_a, knee_a, foot_a, style):
    knee = (hip[0] + math.sin(thigh_a) * style.thigh, hip[1] + math.cos(thigh_a) * style.thigh)
    shin_a = thigh_a - knee_a
    ankle = (knee[0] + math.sin(shin_a) * style.shin, knee[1] + math.cos(shin_a) * style.shin)
    # Foot points forward, pitched down by foot_a.
    toe = (ankle[0] + math.cos(foot_a) * style.foot, ankle[1] + math.sin(foot_a) * style.foot + 0.8)
    return knee, ankle, toe


def sole_y(ankle, toe, style):
    return max(ankle[1], toe[1]) + style.sole * 0.9


def build(style, hip, lean, legs, head_tilt=0.0, aim=None, arms=None, gun_offset=(0.0, 0.0), tail_phase=0.0, breath=0.0):
    """Joint positions for a right-facing figure.

    legs: ((thigh, knee, foot) near, (thigh, knee, foot) far) in radians.
    aim: key of MUZZLE (rifle held with both hands) or None.
    arms: ((upper, elbow) near, (upper, elbow) far) FK angles when no rifle.
    """
    up = (math.sin(lean), -math.cos(lean))
    fwd = (math.cos(lean), math.sin(lean))
    down = (-up[0], -up[1])
    neck = add(hip, up, style.torso)
    head_up = (math.sin(lean + head_tilt), -math.cos(lean + head_tilt))
    head_fwd = (math.cos(lean + head_tilt), math.sin(lean + head_tilt))
    head = add(neck, head_up, style.neck + style.head_r)
    j = {
        "up": up,
        "fwd": fwd,
        "hip": hip,
        "neck": neck,
        "head": head,
        "head_up": head_up,
        "head_fwd": head_fwd,
        "chest": add(add(neck, down, 6.4 + breath * 0.3), fwd, 0.6),
        "belly": add(add(hip, up, 4.4), fwd, 0.3),
        "sh_n": add(add(neck, down, 2.6), fwd, 1.0),
        "sh_f": add(add(neck, down, 2.6), fwd, -1.6),
        "hp_n": add(hip, fwd, 1.2),
        "hp_f": add(hip, fwd, -1.0),
        "tail_phase": tail_phase,
        "breath": breath,
    }
    for side, (ta, ka, fa) in zip(("n", "f"), legs):
        knee, ankle, toe = leg_chain(j["hp_" + side], ta, ka, fa, style)
        j["kn_" + side] = knee
        j["an_" + side] = ankle
        j["to_" + side] = toe

    if aim is not None:
        direction = AIM_DIR[aim]
        muzzle = add(muzzle_px(aim), gun_offset)
        p = perp(direction)
        length = gun_length(style)
        stock = add(muzzle, direction, -length)
        j["gun"] = (stock, direction)
        grip = add(add(muzzle, direction, -length * 0.66), p, 2.2)
        fore = add(add(muzzle, direction, -length * 0.36), p, 1.3)
        el_n, ha_n = two_bone_ik(j["sh_n"], fore, style.upper_arm, style.forearm, 1.0)
        el_f, ha_f = two_bone_ik(j["sh_f"], grip, style.upper_arm, style.forearm, 1.0)
        j.update(el_n=el_n, ha_n=ha_n, el_f=el_f, ha_f=ha_f)
    else:
        arms = arms or ((0.3, 0.6), (-0.2, 0.5))
        for side, (ua, ea) in zip(("n", "f"), arms):
            shoulder = j["sh_" + side]
            elbow = (shoulder[0] + math.sin(ua) * style.upper_arm, shoulder[1] + math.cos(ua) * style.upper_arm)
            fa = ua + ea
            hand = (elbow[0] + math.sin(fa) * style.forearm, elbow[1] + math.cos(fa) * style.forearm)
            j["el_" + side] = elbow
            j["ha_" + side] = hand
    return j


def transform(j, center, angle, offset=(0.0, 0.0)):
    """Rotate a whole skeleton about `center` and shift it (spins, deaths)."""
    out = {}
    for key, value in j.items():
        if key in ("up", "fwd", "head_up", "head_fwd"):
            out[key] = rotate_point(value, (0.0, 0.0), angle)
        elif key == "gun":
            stock, direction = value
            out[key] = (add(rotate_point(stock, center, angle), offset), rotate_point(direction, (0.0, 0.0), angle))
        elif isinstance(value, tuple) and len(value) == 2 and isinstance(value[0], float):
            out[key] = add(rotate_point(value, center, angle), offset)
        else:
            out[key] = value
    return out


def ground_figure(j, style, lift=0.0):
    """Shift a pose vertically so its lowest sole rests on the ground line."""
    lowest = max(sole_y(j["an_n"], j["to_n"], style), sole_y(j["an_f"], j["to_f"], style))
    dy = style.ground - lift - lowest
    return transform(j, (0.0, 0.0), 0.0, (0.0, dy)), dy


# -- drawing ----------------------------------------------------------------------


def gun_length(style):
    return {"rifle": 23.0, "smg": 17.0, "long": 27.0}[style.gun_kind]


def draw_gun(cv, j, style, layer):
    stock, d = j["gun"]
    p = perp(d)
    rot = math.atan2(d[1], d[0])
    length = gun_length(style)
    g, dark, light = style.gun, style.gun_dark, style.gun_light

    def at(along, side):
        return add(add(stock, d, along), p, side)

    if style.gun_kind == "rifle":
        cv.box(at(2.8, 0.9), 2.8, 2.2, rot, dark, layer, bevel=1.0)  # stock
        cv.box(at(9.0, 0.0), 4.6, 2.5, rot, g, layer, z=1.0, bevel=1.3)  # receiver
        cv.box(at(10.6, 4.2), 1.5, 2.6, rot + 0.2, dark, layer, z=0.5)  # magazine
        cv.box(at(6.4, 3.4), 1.0, 1.8, rot - 0.25, dark, layer, z=0.4)  # pistol grip
        cv.box(at(16.0, 0.4), 3.4, 2.0, rot, g, layer, z=1.0, cyl=True)  # handguard
        cv.box(at(21.0, -0.2), 2.4, 1.0, rot, light, layer, z=1.2, cyl=True)  # barrel
        cv.box(at(9.2, -2.9), 3.0, 0.9, rot, light, layer, z=1.5, cyl=True)  # carry rail
        cv.box(at(22.4, -1.6), 0.6, 0.9, rot, dark, layer, z=1.6)  # front sight
    elif style.gun_kind == "smg":
        cv.box(at(2.2, 0.8), 2.2, 1.4, rot, dark, layer)
        cv.box(at(7.6, 0.0), 3.8, 2.0, rot, g, layer, z=1.0, bevel=1.2)
        cv.box(at(8.4, 3.8), 1.1, 2.6, rot + 0.05, dark, layer, z=0.5)
        cv.box(at(5.6, 2.8), 0.9, 1.5, rot - 0.25, dark, layer, z=0.4)
        cv.box(at(13.6, -0.4), 3.4, 0.9, rot, light, layer, z=1.2, cyl=True)
    else:  # long scoped rifle
        cv.box(at(3.0, 0.8), 3.0, 2.3, rot, dark, layer)
        cv.box(at(9.8, 0.0), 4.8, 2.2, rot, g, layer, z=1.0, bevel=1.2)
        cv.box(at(9.0, -3.4), 3.6, 1.3, rot, dark, layer, z=1.8, cyl=True)  # scope
        cv.box(at(7.2, 3.0), 1.0, 1.8, rot - 0.25, dark, layer, z=0.4)
        cv.box(at(17.0, 0.2), 3.0, 1.6, rot, g, layer, z=1.1, cyl=True)  # handguard
        cv.box(at(21.6, -0.2), 3.6, 1.1, rot, light, layer, z=1.2, cyl=True)
        cv.box(at(25.4, -0.2), 1.4, 1.4, rot, dark, layer, z=1.3)  # muzzle brake
    return at(length, 0.0)


def draw_leg(cv, j, side, style, layer, z=0.0):
    hp, kn, an, to = j["hp_" + side], j["kn_" + side], j["an_" + side], j["to_" + side]
    cv.capsule(hp, kn, style.thigh_r[0], style.thigh_r[1], style.pants, layer, z)
    cv.capsule(kn, an, style.shin_r[0], style.shin_r[1], style.pants, layer, z)
    # Boot: shaft plus foot.
    shaft_top = add(an, norm((kn[0] - an[0], kn[1] - an[1])), 2.4)
    cv.capsule(shaft_top, an, style.boot_r, style.boot_r, style.boots, layer, z + 1.0)
    cv.capsule(an, to, style.boot_r * 0.95, style.boot_r * 0.8, style.boots, layer, z + 1.0)
    # Knee pad crease.
    cv.shade_capsule(kn, kn, 1.1, 0.18, only=[style.pants])


def draw_arm(cv, j, side, style, layer, z=0.0):
    sh, el, ha = j["sh_" + side], j["el_" + side], j["ha_" + side]
    sleeve = style.skin if style.shirtless else style.shirt
    if side == "n":
        # Deltoid, so the shoulder reads broad and muscular.
        cv.ellipse(add(sh, norm((el[0] - sh[0], el[1] - sh[1])), 1.2), style.arm_r[0] + 0.6, style.arm_r[0] + 0.6, 0.0, sleeve, layer, z + 0.5)
    cv.capsule(sh, el, style.arm_r[0], style.arm_r[1], sleeve, layer, z)
    cv.capsule(el, ha, style.fore_r[0], style.fore_r[1], style.skin if style.shirtless else style.shirt, layer, z)
    if not style.shirtless:
        # Rolled cuff and bare wrist.
        wrist = add(ha, norm((el[0] - ha[0], el[1] - ha[1])), 2.0)
        cv.capsule(wrist, ha, style.fore_r[1] * 0.85, style.fore_r[1] * 0.8, style.skin, layer, z + 0.5)
    cv.ellipse(ha, style.hand_r, style.hand_r, 0.0, style.gloves or style.skin, layer, z + 1.0)


def draw_head(cv, j, style, layer):
    c, u, f = j["head"], j["head_up"], j["head_fwd"]
    r = style.head_r
    cv.ellipse(c, r, r, 0.0, style.skin, layer, z=1.0)
    jaw_a = add(add(c, f, 0.6), u, -1.0)
    jaw_b = add(add(c, f, 2.3), u, -3.0)
    cv.capsule(jaw_a, jaw_b, 2.4, 2.0, style.skin, layer, z=1.0)
    cv.capsule(add(add(c, f, 3.6), u, 0.2), add(add(c, f, 4.6), u, -0.5), 0.9, 0.8, style.skin, layer, z=2.0)
    neck_top = add(c, u, -r + 0.5)
    cv.capsule(j["neck"], neck_top, 2.3, 2.3, style.skin, layer, z=-1.0)

    def local(px, py):
        dx = px - c[0]
        dy = py - c[1]
        return dx * f[0] + dy * f[1], dx * u[0] + dy * u[1]

    along, height = local(cv.px, cv.py)
    near_head = (along * along + height * height) <= (r + 1.2) ** 2

    if style.helmet is not None:
        cv.ellipse(add(add(c, u, 1.4), f, -0.4), r + 1.2, r + 0.4, math.atan2(f[1], f[0]), style.helmet, layer, z=3.0, rz=r)
        brim_a = add(add(c, u, 0.6), f, 2.0)
        brim_b = add(add(c, u, 0.2), f, 6.0)
        cv.capsule(brim_a, brim_b, 1.0, 0.8, style.helmet, layer, z=4.0)
        cv.paint_mask(near_head & (height > 0.5 - 0.15 * along), style.helmet, only=[style.skin])
    elif style.beret is not None:
        cv.ellipse(add(add(c, u, 2.4), f, -0.8), r + 0.6, 2.4, math.atan2(f[1], f[0]) + 0.18, style.beret, layer, z=3.0)
        cv.paint_mask(near_head & (height > 1.6 - 0.2 * along) & (along < 2.0), style.hair, only=[style.skin])
    else:
        hair_mask = near_head & ((height > 2.6 + 0.08 * along) | (along < -2.0))
        cv.paint_mask(hair_mask, style.hair, only=[style.skin])
        # Spiky crown and a lock at the back.
        cv.capsule(add(add(c, u, 3.2), f, -1.0), add(add(c, u, 4.8), f, -3.6), 1.6, 1.0, style.hair, layer, z=0.5)
        cv.capsule(add(add(c, u, 1.6), f, -3.6), add(add(c, u, 0.4), f, -5.8), 1.6, 0.9, style.hair, layer, z=0.5)
        cv.capsule(add(add(c, u, 4.0), f, 0.8), add(add(c, u, 5.4), f, 2.6), 1.2, 0.7, style.hair, layer, z=0.5)

    if style.band is not None:
        band_mask = near_head & (abs(height - (1.9 + 0.1 * along)) <= 1.0) & (along < 4.4)
        cv.paint_mask(band_mask, style.band, only=[style.skin, style.hair])
        knot = add(add(c, u, 2.2), f, -r - 0.4)
        cv.ellipse(knot, 1.7, 1.5, 0.0, style.band, layer, z=2.0)

    # Eye, brow and ear as decals so they follow rotation.
    eye = add(add(c, f, 2.7), u, -0.9)
    cv.paint_pixels([eye], style.eye, only=[style.skin])
    brow = add(add(c, f, 2.0), u, 0.2)
    cv.shade_capsule(brow, add(brow, f, 2.4), 0.55, -0.4, only=[style.skin])
    mouth = add(add(c, f, 3.0), u, -3.4)
    cv.shade_capsule(mouth, add(mouth, f, 1.2), 0.5, -0.3, only=[style.skin])
    ear = add(add(c, f, -0.6), u, -0.2)
    cv.shade_capsule(ear, ear, 0.9, -0.22, only=[style.skin])


def draw_tails(cv, j, style, layer):
    if style.band is None or not style.bandana_tails:
        return
    c, u, f = j["head"], j["head_up"], j["head_fwd"]
    knot = add(add(c, u, 2.2), f, -style.head_r - 0.8)
    phase = j["tail_phase"]
    for k, (length, spread) in enumerate(((7.0, 0.5), (5.6, -1.1))):
        pts = [knot]
        for s in range(1, 4):
            t = s / 3.0
            wave = math.sin(phase + t * 2.6 + k * 1.3) * 1.3 * t
            p = add(add(knot, f, -length * t), u, spread * t + wave - 0.6 * t)
            pts.append(p)
        for a, b in zip(pts, pts[1:]):
            cv.capsule(a, b, 1.25 - 0.15 * k, 0.95 - 0.15 * k, style.band, layer, z=0.0)


def draw_torso(cv, j, style, layer):
    lean = math.atan2(j["fwd"][1], j["fwd"][0])
    top = style.skin if style.shirtless else style.shirt
    cv.ellipse(j["chest"], style.chest_rx + j["breath"] * 0.3, style.chest_ry, lean, top, layer, z=1.0, rz=5.0)
    cv.ellipse(j["belly"], style.belly_rx, style.belly_ry, lean, top, layer, z=0.5, rz=4.0)
    hip = j["hip"]
    cv.ellipse(add(hip, j["up"], 0.4), style.belly_rx + 0.3, 4.4, lean, style.pants, layer, z=0.8, rz=4.0)
    up, fwd = j["up"], j["fwd"]

    # Belt with buckle.
    belt_c = add(hip, up, 3.4)
    belt_a = add(belt_c, fwd, -7.0)
    belt_b = add(belt_c, fwd, 7.0)
    cv.paint_capsule(belt_a, belt_b, 1.25, style.belt, only=[style.pants, top])
    cv.paint_pixels([add(belt_c, fwd, 4.6), add(belt_c, fwd, 3.6)], style.brass, only=[style.belt])

    if style.shirtless:
        # Pecs and abs.
        chest = j["chest"]
        pec_a = add(add(chest, up, -2.4), fwd, 0.6)
        pec_b = add(add(chest, up, -1.6), fwd, 5.2)
        cv.shade_capsule(pec_a, pec_b, 0.6, -0.28, only=[style.skin])
        belly = j["belly"]
        for k in range(2):
            a = add(add(belly, up, 1.6 - k * 2.4), fwd, 2.4)
            cv.shade_capsule(a, add(a, fwd, 2.2), 0.5, -0.2, only=[style.skin])
    if style.strap is not None:
        a = add(add(j["neck"], up, -1.6), fwd, -4.0)
        b = add(add(hip, up, 6.0), fwd, 5.4)
        cv.paint_capsule(a, b, 1.35, style.strap, only=[top])
        bullets = []
        for k in range(1, 7):
            bullets.append(add(a, (b[0] - a[0], b[1] - a[1]), k / 7.0))
        cv.paint_pixels(bullets, style.brass, only=[style.strap])
    if style.vest is not None:
        chest = j["chest"]
        cv.paint_mask(
            ((cv.px - chest[0]) * fwd[0] + (cv.py - chest[1]) * fwd[1] > -5.5)
            & (-((cv.px - hip[0]) * up[0] + (cv.py - hip[1]) * up[1]) < -3.0),
            style.vest,
            only=[top],
        )


def draw_figure(cv, j, style, gun=True):
    """Far limbs, torso and head, rifle, near limbs, from back to front."""
    draw_tails(cv, j, style, 1)
    draw_leg(cv, j, "f", style, 0, z=-1.0)
    draw_arm(cv, j, "f", style, 1)
    draw_torso(cv, j, style, 2)
    draw_head(cv, j, style, 2)
    draw_leg(cv, j, "n", style, 3)
    if gun and "gun" in j:
        draw_gun(cv, j, style, 4)
    draw_arm(cv, j, "n", style, 5)


def render_figure(j, style, gun=True, flash=None):
    cv = Canvas(CELL, CELL)
    draw_figure(cv, j, style, gun)
    img = cv.render()
    if flash is not None and gun and "gun" in j:
        draw_flash(img, flash)
    return img


def draw_flash(img, at):
    """A small muzzle flash burst baked into firing frames."""
    x, y = at
    core = (255, 250, 220)
    mid = (255, 214, 96)
    edge = (246, 128, 40)
    for dx in range(-3, 4):
        for dy in range(-3, 4):
            d = abs(dx) + abs(dy)
            if d <= 1:
                color = core
            elif d <= 2:
                color = mid
            elif d == 3 and (dx == 0 or dy == 0):
                color = edge
            else:
                continue
            xx, yy = int(x + dx), int(y + dy)
            if 0 <= xx < img.shape[1] and 0 <= yy < img.shape[0]:
                img[yy, xx, :3] = color
                img[yy, xx, 3] = 255


# -- poses -------------------------------------------------------------------------

D = math.radians

# One leg's run keys: (thigh, knee, foot) in degrees. The other leg runs four
# frames behind.
RUN_KEYS = [
    (34, 14, -12),
    (16, 38, -2),
    (-2, 24, 2),
    (-24, 18, 22),
    (-40, 44, 40),
    (-22, 96, 52),
    (18, 112, 34),
    (44, 62, 2),
]
RUN_LIFT = [0.0, 0.0, 0.6, 1.4, 1.8, 1.2, 0.6, 0.0]


def run_legs(i):
    near = RUN_KEYS[i % 8]
    far = RUN_KEYS[(i + 4) % 8]
    return (tuple(D(v) for v in near), tuple(D(v) for v in far))


def idle_legs():
    return ((D(9), D(6), D(0)), (D(-11), D(9), D(0)))


def commando_frames(style):
    rows = []
    hip0 = (31.0, style.stand_hip())

    def posed(legs, lean, aim, lift=0.0, tail=0.0, breath=0.0, head_tilt=0.0, gun_bob=0.0):
        j = build(style, hip0, lean, legs, head_tilt=head_tilt, aim=None, tail_phase=tail, breath=breath)
        j, dy = ground_figure(j, style, lift)
        hip = j["hip"]
        return build(
            style,
            hip,
            lean,
            legs,
            head_tilt=head_tilt,
            aim=aim,
            gun_offset=(0.0, (hip[1] - hip0[1]) * 0.6 + gun_bob),
            tail_phase=tail,
            breath=breath,
        )

    def idle_row(aim, lean, head_tilt=0.0):
        frames = []
        for i in range(8):
            breath = math.sin(i / 8 * math.tau)
            sink = D(7) if i in (3, 4, 5) else 0.0
            (tn, kn, fn), (tf, kf, ff) = idle_legs()
            legs = ((tn + sink * 0.5, kn + sink, fn), (tf + sink * 0.5, kf + sink, ff))
            j = posed(legs, lean, aim, tail=i / 8 * math.tau, breath=breath, head_tilt=head_tilt)
            frames.append(render_figure(j, style))
        return frames

    def run_row(aim, lean, head_tilt=0.0):
        frames = []
        for i in range(8):
            j = posed(run_legs(i), lean, aim, lift=RUN_LIFT[i], tail=i / 8 * math.tau * 2, head_tilt=head_tilt)
            frames.append(render_figure(j, style))
        return frames

    rows.append(idle_row("fwd", D(4)))
    rows.append(idle_row("up", D(-2), head_tilt=D(-12)))
    rows.append(run_row("fwd", D(10)))
    rows.append(run_row("diag_up", D(6), head_tilt=D(-10)))
    rows.append(run_row("diag_down", D(12), head_tilt=D(8)))
    rows.append(spin_row(style))
    rows.append(fall_down_row(style))
    rows.append(death_row(style))
    return rows


def spin_row(style):
    """Somersault: a tucked ball turning a full circle over eight frames."""
    frames = []
    center = CENTER
    for i in range(8):
        legs = ((D(128), D(158), D(70)), (D(116), D(150), D(70)))
        arms = ((D(28), D(70)), (D(16), D(86)))
        j = build(style, (0.0, 0.0), D(58), legs, head_tilt=D(34), aim=None, arms=arms, tail_phase=i * 0.9)
        pts = [j[k] for k in ("hip", "neck", "head", "chest", "kn_n", "an_n", "kn_f", "an_f")]
        cx = sum(p[0] for p in pts) / len(pts)
        cy = sum(p[1] for p in pts) / len(pts)
        j = transform(j, (0.0, 0.0), 0.0, (center[0] - cx, center[1] - cy))
        j = transform(j, center, D(45) * i)
        frames.append(render_figure(j, style, gun=False))
    return frames


def fall_down_row(style):
    """Dropping without a jump, rifle pointed at the ground."""
    frames = []
    hip0 = (30.0, style.stand_hip() - 3.0)
    for i in range(8):
        kick = math.sin(i / 8 * math.tau)
        legs = ((D(30 + 10 * kick), D(62 + 12 * kick), D(28)), (D(-14 - 8 * kick), D(48 - 10 * kick), D(40)))
        j = build(style, hip0, D(6), legs, head_tilt=D(14), aim="down", tail_phase=i / 8 * math.tau * 2)
        frames.append(render_figure(j, style))
    return frames


def death_row(style):
    """Blown backwards off the feet, then flat on the ground."""
    frames = []
    keys = [
        # (rotation deg, drift, height above ground, legs, arms)
        (-18, -2, 2, ((10, 20, 10), (-20, 30, 10)), ((-150, -20), (-170, -30))),
        (-40, -5, 7, ((30, 40, 20), (-10, 50, 20)), ((-160, -30), (-140, -40))),
        (-66, -8, 9, ((40, 50, 20), (10, 60, 20)), ((-170, -20), (-150, -30))),
        (-82, -11, 5, ((30, 30, 10), (0, 30, 10)), ((-175, -10), (-160, -20))),
        (-90, -13, 0, ((12, 8, 0), (-6, 10, 0)), ((-178, 0), (-168, -6))),
        (-86, -14, 2, ((16, 14, 0), (-4, 14, 0)), ((-174, -6), (-164, -10))),
        (-90, -14, 0, ((10, 6, 0), (-6, 8, 0)), ((-178, 0), (-170, -4))),
        (-90, -14, 0, ((8, 4, 0), (-6, 6, 0)), ((-178, 0), (-170, -4))),
    ]
    radii = {
        "hip": 4.4, "neck": 2.4, "head": style.head_r + 1.0, "chest": style.chest_rx,
        "belly": style.belly_rx, "an_n": style.boot_r, "an_f": style.boot_r,
        "to_n": style.boot_r, "to_f": style.boot_r, "kn_n": style.thigh_r[1], "kn_f": style.thigh_r[1],
        "ha_n": style.hand_r, "ha_f": style.hand_r, "el_n": style.arm_r[1], "el_f": style.arm_r[1],
    }
    for rot, drift, height, legs, arms in keys:
        legs_r = tuple(tuple(D(v) for v in leg) for leg in legs)
        arms_r = tuple(tuple(D(v) for v in arm) for arm in arms)
        hip = (CENTER[0], style.stand_hip())
        j = build(style, hip, D(-6), legs_r, head_tilt=D(-10), aim=None, arms=arms_r, tail_phase=rot * 0.05)
        j = transform(j, hip, D(rot))
        left = min(j[k][0] - r for k, r in radii.items())
        right = max(j[k][0] + r for k, r in radii.items())
        lowest = max(j[k][1] + r for k, r in radii.items())
        shift_x = (CENTER[0] + drift * 0.4) - (left + right) / 2.0
        shift_x = max(2.0 - left, min(CELL - 2.0 - right, shift_x))
        j = transform(j, (0.0, 0.0), 0.0, (shift_x, style.ground - height - lowest))
        img = render_figure(j, style, gun=False)
        # Nothing may hang below the ground line once the body lands.
        img[int(style.ground) + 1 :, :, 3] = 0
        frames.append(img)
    return frames


# -- infantry ------------------------------------------------------------------------


def soldier_frames(style):
    """Red Falks runner: run, airborne and death rows."""
    rows = []
    hip0 = (31.0, style.stand_hip())

    def posed(legs, lean, aim, lift=0.0, head_tilt=0.0):
        j = build(style, hip0, lean, legs, head_tilt=head_tilt, aim=None)
        j, _ = ground_figure(j, style, lift)
        return build(style, j["hip"], lean, legs, head_tilt=head_tilt, aim=aim,
                     gun_offset=(-3.0, (j["hip"][1] - hip0[1]) * 0.6 + 2.0))

    rows.append([render_figure(posed(run_legs(i), D(12), "fwd", RUN_LIFT[i]), style) for i in range(8)])
    air = []
    for i in range(8):
        flail = math.sin(i / 8 * math.tau)
        legs = ((D(40 + 12 * flail), D(80 + 10 * flail), D(20)), (D(-20 - 10 * flail), D(70), D(40)))
        j = build(style, (31.0, style.stand_hip() - 2.0), D(8), legs, aim="fwd", gun_offset=(-3.0, 2.0 + flail))
        air.append(render_figure(j, style))
    rows.append(air)
    rows.append(death_row(style))
    return rows


SNIPER_ANGLES = [-80, -60, -45, -30, -15, 0, 20, 45]


def sniper_frames(style):
    """Rifleman aiming at eight angles, the same eight firing, then death."""
    aim_row = []
    fire_row = []
    hip0 = (30.0, style.stand_hip())
    legs = ((D(16), D(10), D(0)), (D(-14), D(12), D(0)))
    for deg in SNIPER_ANGLES:
        for fire in (False, True):
            a = D(-deg)
            direction = (math.cos(a), math.sin(a))
            lean = D(4) + a * 0.15
            j = build(style, hip0, lean, legs, head_tilt=a * 0.35, aim=None)
            # Shoulder the rifle: stock near the far shoulder, pointing at `a`.
            pivot = add(j["sh_n"], (1.5, 1.0))
            kick = -1.6 if fire else 0.0
            length = gun_length(style)
            stock = add(pivot, direction, -7.0 + kick)
            muzzle = add(stock, direction, length)
            j["gun"] = (stock, direction)
            p = perp(direction)
            grip = add(add(stock, direction, 7.0), p, 2.0)
            fore = add(add(stock, direction, 15.0), p, 1.2)
            j["el_n"], j["ha_n"] = two_bone_ik(j["sh_n"], fore, style.upper_arm, style.forearm, 1.0)
            j["el_f"], j["ha_f"] = two_bone_ik(j["sh_f"], grip, style.upper_arm, style.forearm, 1.0)
            img = render_figure(j, style, flash=add(muzzle, direction, 2.0) if fire else None)
            (fire_row if fire else aim_row).append(img)
    return [aim_row, fire_row, death_row(style)]


def sniper_muzzles(style):
    """Muzzle offsets (game units, y up) for each sniper aim frame."""
    out = []
    hip0 = (30.0, style.stand_hip())
    legs = ((D(16), D(10), D(0)), (D(-14), D(12), D(0)))
    for deg in SNIPER_ANGLES:
        a = D(-deg)
        direction = (math.cos(a), math.sin(a))
        j = build(style, hip0, D(4) + a * 0.15, legs, head_tilt=a * 0.35, aim=None)
        pivot = add(j["sh_n"], (1.5, 1.0))
        stock = add(pivot, direction, -7.0)
        muzzle = add(stock, direction, gun_length(style))
        out.append((round(muzzle[0] - CENTER[0], 1), round(CENTER[1] - muzzle[1], 1)))
    return out


# -- styles ---------------------------------------------------------------------------


def gun_mats():
    return dict(
        gun=Mat((128, 138, 156), spec=0.55, shine=10, rim=0.3, lo=0.36, hi=1.32),
        gun_dark=Mat((62, 64, 76), spec=0.35, shine=8, lo=0.4, hi=1.5),
        gun_light=Mat((176, 184, 196), spec=0.6, shine=12, lo=0.4, hi=1.25),
    )


def andy_style():
    return Style(
        skin=Mat((236, 170, 122), lo=0.42, hi=1.22),
        hair=Mat((236, 196, 92), lo=0.42, hi=1.25),
        band=Mat((214, 38, 40), lo=0.40, hi=1.30),
        pants=Mat((50, 92, 186), lo=0.36, hi=1.35),
        boots=Mat((86, 62, 46), lo=0.38, hi=1.30),
        belt=Mat((112, 78, 44)),
        strap=Mat((104, 72, 40)),
        brass=Mat((222, 180, 74), spec=0.6, colors=[(160, 112, 40), (222, 180, 74), (250, 226, 140)]),
        gloves=Mat((66, 60, 56)),
        **gun_mats(),
    )


def rodrigo_style():
    return Style(
        skin=Mat((206, 142, 98), lo=0.42, hi=1.22),
        hair=Mat((52, 36, 30), lo=0.5, hi=1.7),
        band=Mat((236, 186, 44), lo=0.40, hi=1.22),
        pants=Mat((58, 132, 70), lo=0.36, hi=1.35),
        boots=Mat((58, 52, 50), lo=0.40, hi=1.40),
        belt=Mat((96, 70, 44)),
        strap=Mat((96, 66, 40)),
        brass=Mat((222, 180, 74), colors=[(160, 112, 40), (222, 180, 74), (250, 226, 140)]),
        gloves=Mat((50, 46, 44)),
        torso=14.0,
        chest_rx=6.6,
        arm_r=(2.9, 2.5),
        fore_r=(2.6, 2.2),
        **gun_mats(),
    )


def soldier_style():
    return Style(
        skin=Mat((214, 160, 120), lo=0.42, hi=1.2),
        hair=Mat((60, 44, 36)),
        helmet=Mat((96, 108, 72), spec=0.25, shine=8),
        shirt=Mat((164, 52, 52), lo=0.36, hi=1.3),
        vest=Mat((88, 96, 64)),
        pants=Mat((112, 44, 48), lo=0.36, hi=1.3),
        boots=Mat((52, 46, 44), lo=0.4, hi=1.4),
        belt=Mat((70, 60, 40)),
        brass=Mat(colors=[(140, 110, 50), (200, 170, 80), (236, 214, 130)]),
        gloves=Mat((52, 48, 44)),
        shirtless=False,
        gun_kind="smg",
        ground=51.0,
        head_r=4.4,
        torso=13.0,
        **gun_mats(),
    )


def sniper_style():
    return Style(
        skin=Mat((206, 150, 110), lo=0.42, hi=1.2),
        hair=Mat((50, 36, 30)),
        beret=Mat((176, 36, 44), lo=0.4, hi=1.3),
        shirt=Mat((112, 120, 84), lo=0.36, hi=1.3),
        vest=Mat((140, 44, 48)),
        pants=Mat((86, 92, 64), lo=0.36, hi=1.3),
        boots=Mat((48, 42, 40), lo=0.4, hi=1.4),
        belt=Mat((70, 58, 40)),
        brass=Mat(colors=[(140, 110, 50), (200, 170, 80), (236, 214, 130)]),
        gloves=Mat((52, 48, 44)),
        shirtless=False,
        gun_kind="long",
        ground=49.0,
        head_r=4.4,
        torso=12.6,
        thigh=9.2,
        shin=8.8,
        **gun_mats(),
    )
