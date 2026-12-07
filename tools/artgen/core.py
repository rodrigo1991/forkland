"""A tiny pseudo-3D sprite renderer.

Sprites are built from shaded primitives (capsules, ellipsoids, boxes and
polygons) into a G-buffer, then lit from the top-left, quantized onto
hue-shifted palette ramps and outlined. That is the "pre-rendered" look of
32-bit era 2D games: volumetric shading, but every pixel still sits on a
small hand-picked palette.

Coordinates are image pixels: x grows right, y grows down, z points at the
viewer. Every primitive belongs to a `layer`; a higher layer always covers a
lower one, while primitives on the same layer blend by depth so joints merge.
"""

import colorsys
import math

import numpy as np
from PIL import Image

LIGHT = np.array([-0.55, -0.72, 0.70])
LIGHT = LIGHT / np.linalg.norm(LIGHT)
HALF_VECTOR = LIGHT + np.array([0.0, 0.0, 1.0])
HALF_VECTOR = HALF_VECTOR / np.linalg.norm(HALF_VECTOR)

BAYER4 = (
    np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]) + 0.5
) / 16.0


def clamp01(value):
    return min(1.0, max(0.0, value))


def lerp(a, b, t):
    return a + (b - a) * t


def lerp_color(a, b, t):
    t = clamp01(t)
    return tuple(int(round(a[i] + (b[i] - a[i]) * t)) for i in range(3))


def _shift_hue(hue, target, amount):
    delta = ((target - hue + 0.5) % 1.0) - 0.5
    return (hue + delta * amount) % 1.0


def ramp(
    base,
    n=6,
    lo=0.34,
    hi=1.30,
    shadow_hue=0.72,
    light_hue=0.13,
    shadow_shift=0.22,
    light_shift=0.14,
    shadow_sat=1.15,
    light_sat=0.78,
):
    """A dark-to-light palette ramp around `base` with classic hue shifting:
    shadows lean towards blue-violet, highlights towards warm yellow."""
    r, g, b = (c / 255.0 for c in base)
    hue, sat, val = colorsys.rgb_to_hsv(r, g, b)
    colors = []
    for i in range(n):
        t = i / (n - 1)
        value = val * lerp(lo, hi, t)
        if t < 0.5:
            h = _shift_hue(hue, shadow_hue, (0.5 - t) * 2.0 * shadow_shift)
            s = sat * lerp(shadow_sat, 1.0, t * 2.0)
        else:
            h = _shift_hue(hue, light_hue, (t - 0.5) * 2.0 * light_shift)
            s = sat * lerp(1.0, light_sat, (t - 0.5) * 2.0)
        if value > 1.0:
            s *= max(0.0, 1.0 - (value - 1.0) * 1.4)
            value = 1.0
        rr, gg, bb = colorsys.hsv_to_rgb(h, clamp01(s), clamp01(value))
        colors.append((round(rr * 255), round(gg * 255), round(bb * 255)))
    return colors


class Mat:
    """A material: a palette ramp plus how it reacts to light."""

    registry = []

    def __init__(
        self,
        base=None,
        colors=None,
        n=6,
        amb=0.30,
        diff=0.78,
        spec=0.0,
        shine=14.0,
        rim=0.22,
        dither=0.0,
        emissive=False,
        outline=None,
        **ramp_kw,
    ):
        if colors is None:
            colors = ramp(base, n, **ramp_kw)
        self.colors = np.array(colors, dtype=float)
        self.amb = amb
        self.diff = diff
        self.spec = spec
        self.shine = shine
        self.rim = rim
        self.dither = dither
        self.emissive = emissive
        self.outline = outline
        self.id = len(Mat.registry)
        Mat.registry.append(self)

    def color(self, index):
        index = max(0, min(len(self.colors) - 1, index))
        return tuple(int(c) for c in self.colors[index])


def point_in_poly(px, py, pts):
    inside = np.zeros(px.shape, dtype=bool)
    count = len(pts)
    for i in range(count):
        x1, y1 = pts[i]
        x2, y2 = pts[(i + 1) % count]
        crosses = (y1 > py) != (y2 > py)
        dy = (y2 - y1) if abs(y2 - y1) > 1e-9 else 1e-9
        xint = (x2 - x1) * (py - y1) / dy + x1
        inside ^= crosses & (px < xint)
    return inside


def segment_distance(px, py, a, b):
    ax, ay = a
    bx, by = b
    abx, aby = bx - ax, by - ay
    length2 = abx * abx + aby * aby
    if length2 < 1e-9:
        t = np.zeros_like(px)
    else:
        t = np.clip(((px - ax) * abx + (py - ay) * aby) / length2, 0.0, 1.0)
    cx = ax + t * abx
    cy = ay + t * aby
    return np.hypot(px - cx, py - cy), t, cx, cy


class Canvas:
    """A G-buffer the size of one sprite frame."""

    def __init__(self, w, h):
        self.w = w
        self.h = h
        ys, xs = np.mgrid[0:h, 0:w].astype(float)
        self.px = xs + 0.5
        self.py = ys + 0.5
        self.key = np.full((h, w), -np.inf)
        self.nrm = np.zeros((h, w, 3))
        self.nrm[..., 2] = 1.0
        self.mat = np.full((h, w), -1, dtype=int)
        self.layer = np.full((h, w), -(10**6), dtype=int)
        self.bias = np.zeros((h, w))

    # -- rasterization -----------------------------------------------------

    def _bounds(self, x0, y0, x1, y1):
        xa = max(0, int(math.floor(x0)) - 1)
        xb = min(self.w, int(math.ceil(x1)) + 1)
        ya = max(0, int(math.floor(y0)) - 1)
        yb = min(self.h, int(math.ceil(y1)) + 1)
        if xa >= xb or ya >= yb:
            return None
        return (slice(ya, yb), slice(xa, xb))

    def _put(self, sl, mask, depth, normal, mat, layer):
        key = layer * 1000.0 + depth
        current = self.key[sl]
        update = mask & (key > current)
        if not update.any():
            return
        current[update] = key[update]
        self.nrm[sl][update] = normal[update]
        self.mat[sl][update] = mat.id
        self.layer[sl][update] = layer
        # Creases painted on whatever was here before are now covered.
        self.bias[sl][update] = 0.0

    @staticmethod
    def _normalize(nx, ny, nz):
        length = np.sqrt(nx * nx + ny * ny + nz * nz)
        length = np.maximum(length, 1e-6)
        return np.stack([nx / length, ny / length, nz / length], axis=-1)

    def capsule(self, a, b, ra, rb=None, mat=None, layer=0, z=0.0, flat=0.0):
        """A swept sphere from `a` (radius `ra`) to `b` (radius `rb`)."""
        rb = ra if rb is None else rb
        sl = self._bounds(
            min(a[0] - ra, b[0] - rb),
            min(a[1] - ra, b[1] - rb),
            max(a[0] + ra, b[0] + rb),
            max(a[1] + ra, b[1] + rb),
        )
        if sl is None:
            return
        px, py = self.px[sl], self.py[sl]
        dist, t, cx, cy = segment_distance(px, py, a, b)
        radius = ra + t * (rb - ra)
        radius = np.maximum(radius, 1e-3)
        mask = dist <= radius
        q = np.clip(dist / radius, 0.0, 1.0)
        nz = np.sqrt(1.0 - q * q)
        nx = (px - cx) / radius * (1.0 - flat)
        ny = (py - cy) / radius * (1.0 - flat)
        normal = self._normalize(nx, ny, nz + flat)
        self._put(sl, mask, z + radius * nz, normal, mat, layer)

    def ellipse(self, c, rx, ry, rot=0.0, mat=None, layer=0, z=0.0, rz=None, flat=0.0, tilt=(0.0, 0.0)):
        """An ellipsoid seen from the front, rotated by `rot` radians. `tilt`
        leans its normals (in screen space) to darken or light a whole blob."""
        rz = min(rx, ry) if rz is None else rz
        reach = max(rx, ry)
        sl = self._bounds(c[0] - reach, c[1] - reach, c[0] + reach, c[1] + reach)
        if sl is None:
            return
        px, py = self.px[sl], self.py[sl]
        cs, sn = math.cos(rot), math.sin(rot)
        lx = px - c[0]
        ly = py - c[1]
        u = (lx * cs + ly * sn) / rx
        v = (-lx * sn + ly * cs) / ry
        q2 = u * u + v * v
        mask = q2 <= 1.0
        w = np.sqrt(np.clip(1.0 - q2, 0.0, 1.0))
        nlx = u / rx * (1.0 - flat)
        nly = v / ry * (1.0 - flat)
        nlz = w / rz + flat
        nx = nlx * cs - nly * sn + tilt[0]
        ny = nlx * sn + nly * cs + tilt[1]
        normal = self._normalize(nx, ny, nlz)
        self._put(sl, mask, z + rz * w, normal, mat, layer)

    def box(
        self,
        c,
        hx,
        hy,
        rot=0.0,
        mat=None,
        layer=0,
        z=0.0,
        bevel=1.0,
        cyl=False,
        tilt=(0.0, 0.0),
    ):
        """An oriented box. `cyl` rounds it across its short (v) axis like a
        pipe; otherwise its rim is bevelled by `bevel` pixels."""
        reach = math.hypot(hx, hy)
        sl = self._bounds(c[0] - reach, c[1] - reach, c[0] + reach, c[1] + reach)
        if sl is None:
            return
        px, py = self.px[sl], self.py[sl]
        cs, sn = math.cos(rot), math.sin(rot)
        lx = px - c[0]
        ly = py - c[1]
        u = lx * cs + ly * sn
        v = -lx * sn + ly * cs
        mask = (np.abs(u) <= hx) & (np.abs(v) <= hy)
        if cyl:
            q = np.clip(v / max(hy, 1e-3), -1.0, 1.0)
            nlx = np.full_like(u, tilt[0])
            nly = q
            nlz = np.sqrt(1.0 - q * q) + 0.05
            depth = z + hy * np.sqrt(1.0 - q * q)
        else:
            ex = hx - np.abs(u)
            ey = hy - np.abs(v)
            bev = max(bevel, 1e-3)
            nlx = np.where(ex < bev, np.sign(u) * (1.0 - ex / bev) * 0.9, 0.0) + tilt[0]
            nly = np.where(ey < bev, np.sign(v) * (1.0 - ey / bev) * 0.9, 0.0) + tilt[1]
            nlz = np.ones_like(u)
            depth = z + bev - np.maximum(0.0, bev - np.minimum(ex, ey))
        nx = nlx * cs - nly * sn
        ny = nlx * sn + nly * cs
        normal = self._normalize(nx, ny, nlz)
        self._put(sl, mask, depth, normal, mat, layer)

    def poly(self, pts, mat=None, layer=0, z=0.0, normal=(0.0, 0.0, 1.0), puff=0.0):
        """A filled polygon. `puff` rounds its normals within that many pixels
        of the edge so flat shapes (leaves, fins, wings) still read as
        volumes."""
        pts = [(float(x), float(y)) for x, y in pts]
        xs = [p[0] for p in pts]
        ys = [p[1] for p in pts]
        sl = self._bounds(min(xs), min(ys), max(xs), max(ys))
        if sl is None:
            return
        px, py = self.px[sl], self.py[sl]
        mask = point_in_poly(px, py, pts)
        base = np.array(normal, dtype=float)
        base = base / np.linalg.norm(base)
        nx = np.full(px.shape, base[0])
        ny = np.full(px.shape, base[1])
        nz = np.full(px.shape, base[2])
        depth = np.full(px.shape, z)
        if puff > 0.0:
            best = np.full(px.shape, np.inf)
            ox = np.zeros(px.shape)
            oy = np.zeros(px.shape)
            for i in range(len(pts)):
                dist, _, cx, cy = segment_distance(px, py, pts[i], pts[(i + 1) % len(pts)])
                closer = dist < best
                best = np.where(closer, dist, best)
                safe = np.maximum(dist, 1e-6)
                ox = np.where(closer, (cx - px) / safe, ox)
                oy = np.where(closer, (cy - py) / safe, oy)
            k = np.clip(1.0 - best / puff, 0.0, 1.0)
            nx = nx * (1.0 - k) + ox * k * 0.95
            ny = ny * (1.0 - k) + oy * k * 0.95
            nz = nz * (1.0 - k * 0.55)
            depth = depth + np.clip(best, 0.0, puff)
        self._put(sl, mask, depth, self._normalize(nx, ny, nz), mat, layer)

    def pixels(self, coords, mat, layer=0, z=0.0, normal=(0.0, 0.0, 1.0)):
        """Plot individual pixels as a flat surface."""
        n = np.array(normal, dtype=float)
        n = n / np.linalg.norm(n)
        for x, y in coords:
            x = int(x)
            y = int(y)
            if 0 <= x < self.w and 0 <= y < self.h:
                key = layer * 1000.0 + z
                if key > self.key[y, x]:
                    self.key[y, x] = key
                    self.nrm[y, x] = n
                    self.mat[y, x] = mat.id
                    self.layer[y, x] = layer
                    self.bias[y, x] = 0.0

    # -- decals --------------------------------------------------------------

    def paint_mask(self, mask, mat, only=None, bias=None):
        """Recolour already-drawn pixels inside `mask`, keeping their shape and
        lighting (belts, straps, stripes, insignia)."""
        sel = mask & (self.mat >= 0)
        if only is not None:
            sel &= np.isin(self.mat, [m.id for m in only])
        self.mat[sel] = mat.id
        if bias is not None:
            self.bias[sel] += bias

    def paint_capsule(self, a, b, r, mat, only=None, bias=None):
        dist, _, _, _ = segment_distance(self.px, self.py, a, b)
        self.paint_mask(dist <= r, mat, only, bias)

    def paint_poly(self, pts, mat, only=None, bias=None):
        self.paint_mask(point_in_poly(self.px, self.py, pts), mat, only, bias)

    def paint_pixels(self, coords, mat, only=None, bias=None):
        mask = np.zeros((self.h, self.w), dtype=bool)
        for x, y in coords:
            x = int(x)
            y = int(y)
            if 0 <= x < self.w and 0 <= y < self.h:
                mask[y, x] = True
        self.paint_mask(mask, mat, only, bias)

    def shade_capsule(self, a, b, r, amount, only=None):
        """Nudge lighting inside a capsule (creases, muscle lines, dents)."""
        dist, _, _, _ = segment_distance(self.px, self.py, a, b)
        sel = (dist <= r) & (self.mat >= 0)
        if only is not None:
            sel &= np.isin(self.mat, [m.id for m in only])
        self.bias[sel] += amount

    # -- shading -------------------------------------------------------------

    def render(self, outline=True, inner=True, outline_scale=0.5, lit_scale=0.75, light=LIGHT):
        """Light, quantize and outline the G-buffer into an RGBA array."""
        h, w = self.h, self.w
        out = np.zeros((h, w, 4), dtype=np.uint8)
        filled = self.mat >= 0
        if not filled.any():
            return out
        n = self.nrm
        ndl = np.clip(n[..., 0] * light[0] + n[..., 1] * light[1] + n[..., 2] * light[2], 0.0, 1.0)
        ndh = np.clip(
            n[..., 0] * HALF_VECTOR[0] + n[..., 1] * HALF_VECTOR[1] + n[..., 2] * HALF_VECTOR[2], 0.0, 1.0
        )
        rim = (1.0 - n[..., 2]) ** 2 * np.clip(n[..., 0] * 0.85 + n[..., 1] * 0.25, 0.0, 1.0)
        yy, xx = np.mgrid[0:h, 0:w]
        bayer = BAYER4[yy % 4, xx % 4] - 0.5

        index = np.zeros((h, w), dtype=int)
        mat_ids = np.unique(self.mat[filled])
        for mid in mat_ids:
            mat = Mat.registry[mid]
            sel = self.mat == mid
            count = len(mat.colors)
            if mat.emissive:
                intensity = 0.55 + 0.5 * n[..., 2]
            else:
                intensity = mat.amb + mat.diff * ndl + mat.rim * rim
                if mat.spec > 0.0:
                    intensity = intensity + mat.spec * ndh ** mat.shine
            intensity = intensity + self.bias
            if mat.dither > 0.0:
                intensity = intensity + bayer * mat.dither / count
            index[sel] = np.clip(np.floor(intensity * count), 0, count - 1)[sel].astype(int)

        if inner:
            contour = np.zeros((h, w), dtype=bool)
            for dy, dx in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                nb_layer = np.full((h, w), -(10**6), dtype=int)
                nb_filled = np.zeros((h, w), dtype=bool)
                ys = slice(max(dy, 0), h + min(dy, 0))
                yd = slice(max(-dy, 0), h + min(-dy, 0))
                xs = slice(max(dx, 0), w + min(dx, 0))
                xd = slice(max(-dx, 0), w + min(-dx, 0))
                nb_layer[yd, xd] = self.layer[ys, xs]
                nb_filled[yd, xd] = filled[ys, xs]
                contour |= filled & nb_filled & (nb_layer > self.layer)
            index[contour] = np.maximum(index[contour] - 2, 0)

        rgb = np.zeros((h, w, 3))
        for mid in mat_ids:
            mat = Mat.registry[mid]
            sel = self.mat == mid
            rgb[sel] = mat.colors[index[sel]]
        out[..., :3] = np.clip(rgb, 0, 255).astype(np.uint8)
        out[..., 3] = np.where(filled, 255, 0).astype(np.uint8)

        if outline:
            self._outline(out, filled, outline_scale, lit_scale)
        return out

    def _outline(self, out, filled, dark_scale, lit_scale):
        h, w = self.h, self.w
        # (dy, dx, lit): offsets to the filled neighbour. An outline pixel up
        # or left of the sprite faces the light and stays a little brighter.
        for dy, dx, lit in ((1, 0, True), (0, 1, True), (-1, 0, False), (0, -1, False)):
            ys = slice(max(dy, 0), h + min(dy, 0))
            yd = slice(max(-dy, 0), h + min(-dy, 0))
            xs = slice(max(dx, 0), w + min(dx, 0))
            xd = slice(max(-dx, 0), w + min(-dx, 0))
            nb_filled = np.zeros((h, w), dtype=bool)
            nb_mat = np.full((h, w), -1, dtype=int)
            nb_filled[yd, xd] = filled[ys, xs]
            nb_mat[yd, xd] = self.mat[ys, xs]
            target = (~filled) & nb_filled & (out[..., 3] == 0)
            if not target.any():
                continue
            for mid in np.unique(nb_mat[target]):
                mat = Mat.registry[mid]
                sel = target & (nb_mat == mid)
                if mat.outline is not None:
                    color = np.array(mat.outline, dtype=float)
                else:
                    color = mat.colors[0] * (lit_scale if lit else dark_scale)
                out[sel, :3] = np.clip(color, 0, 255).astype(np.uint8)
                out[sel, 3] = 255


# -- pixel helpers ---------------------------------------------------------------


def put(img, x, y, color, alpha=255):
    x = int(x)
    y = int(y)
    if 0 <= x < img.shape[1] and 0 <= y < img.shape[0]:
        img[y, x, :3] = color[:3]
        img[y, x, 3] = alpha if len(color) < 4 else color[3]


def put_if_opaque(img, x, y, color):
    x = int(x)
    y = int(y)
    if 0 <= x < img.shape[1] and 0 <= y < img.shape[0] and img[y, x, 3] > 0:
        img[y, x, :3] = color[:3]


def blit(dst, src, x, y):
    """Alpha-composite `src` onto `dst` with its top-left at (x, y)."""
    h, w = src.shape[:2]
    x0, y0 = max(0, x), max(0, y)
    x1, y1 = min(dst.shape[1], x + w), min(dst.shape[0], y + h)
    if x0 >= x1 or y0 >= y1:
        return
    s = src[y0 - y : y1 - y, x0 - x : x1 - x].astype(float)
    d = dst[y0:y1, x0:x1].astype(float)
    sa = s[..., 3:4] / 255.0
    da = d[..., 3:4] / 255.0
    oa = sa + da * (1.0 - sa)
    rgb = (s[..., :3] * sa + d[..., :3] * da * (1.0 - sa)) / np.maximum(oa, 1e-6)
    d[..., :3] = rgb
    d[..., 3:4] = oa * 255.0
    dst[y0:y1, x0:x1] = np.clip(d + 0.5, 0, 255).astype(np.uint8)


def flip_x(img):
    return img[:, ::-1].copy()


def rotate_point(p, center, angle):
    cs, sn = math.cos(angle), math.sin(angle)
    x = p[0] - center[0]
    y = p[1] - center[1]
    return (center[0] + x * cs - y * sn, center[1] + x * sn + y * cs)


def vec(angle, length=1.0):
    return (math.cos(angle) * length, math.sin(angle) * length)


def add(a, b, scale=1.0):
    return (a[0] + b[0] * scale, a[1] + b[1] * scale)


def two_bone_ik(root, target, l1, l2, bend=1.0):
    """Joint (elbow/knee) and end positions for a two-segment limb reaching
    for `target`; `bend` (+1 / -1) picks which side the joint folds to."""
    dx = target[0] - root[0]
    dy = target[1] - root[1]
    full = max(math.hypot(dx, dy), 1e-4)
    dist = min(full, l1 + l2 - 1e-3)
    base = math.atan2(dy, dx)
    cos_a = (l1 * l1 + dist * dist - l2 * l2) / (2 * l1 * dist)
    cos_a = max(-1.0, min(1.0, cos_a))
    angle = base + bend * math.acos(cos_a)
    joint = (root[0] + math.cos(angle) * l1, root[1] + math.sin(angle) * l1)
    end = (root[0] + dx / full * dist, root[1] + dy / full * dist)
    return joint, end


# -- noise -------------------------------------------------------------------------


def value_noise(w, h, cells_x, cells_y, seed):
    """Smooth value noise that tiles seamlessly over a w×h image."""
    rng = np.random.default_rng(seed)
    grid = rng.random((cells_y, cells_x))
    ys, xs = np.mgrid[0:h, 0:w].astype(float)
    gx = (xs + 0.5) / w * cells_x
    gy = (ys + 0.5) / h * cells_y
    x0 = np.floor(gx).astype(int)
    y0 = np.floor(gy).astype(int)
    fx = gx - x0
    fy = gy - y0
    sx = fx * fx * (3 - 2 * fx)
    sy = fy * fy * (3 - 2 * fy)
    x0 %= cells_x
    y0 %= cells_y
    x1 = (x0 + 1) % cells_x
    y1 = (y0 + 1) % cells_y
    top = grid[y0, x0] * (1 - sx) + grid[y0, x1] * sx
    bottom = grid[y1, x0] * (1 - sx) + grid[y1, x1] * sx
    return top * (1 - sy) + bottom * sy


def fbm(w, h, cells_x, cells_y, seed, octaves=4, persistence=0.5):
    total = np.zeros((h, w))
    amp = 1.0
    norm = 0.0
    for i in range(octaves):
        total += value_noise(w, h, cells_x * 2**i, cells_y * 2**i, seed + i * 101) * amp
        norm += amp
        amp *= persistence
    return total / norm


# -- output ------------------------------------------------------------------------


def sheet(rows, cell_w, cell_h):
    """Pack rows of equally sized RGBA frames into one sprite sheet."""
    cols = max(len(row) for row in rows)
    out = np.zeros((cell_h * len(rows), cell_w * cols, 4), dtype=np.uint8)
    for r, row in enumerate(rows):
        for c, frame in enumerate(row):
            if frame.shape[:2] != (cell_h, cell_w):
                raise ValueError(f"frame {r},{c} is {frame.shape[:2]}, expected {(cell_h, cell_w)}")
            out[r * cell_h : (r + 1) * cell_h, c * cell_w : (c + 1) * cell_w] = frame
    return out


def save(img, path):
    Image.fromarray(img, "RGBA").save(path, optimize=True)


def preview(img, path, scale=3, background=(58, 66, 74), grid=None):
    """Upscaled copy on a solid backdrop (and optional cell grid) for review."""
    h, w = img.shape[:2]
    base = np.zeros((h, w, 4), dtype=np.uint8)
    base[..., :3] = background
    base[..., 3] = 255
    if grid is not None:
        gw, gh = grid
        for y in range(0, h, gh):
            base[y, :, :3] = (90, 98, 106)
        for x in range(0, w, gw):
            base[:, x, :3] = (90, 98, 106)
    blit(base, img, 0, 0)
    Image.fromarray(base, "RGBA").resize((w * scale, h * scale), Image.NEAREST).save(path)
