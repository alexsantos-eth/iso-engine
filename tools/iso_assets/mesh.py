"""Shapes as meshes, and the cuts and outlines to make more of them. Nothing here needs Blender."""
import math

import numpy as np

from .shapes import CYLINDER, ELLIPSOID

SHARP = 1e-3  # voxels: how round the edges of something sharp are
FACET = 4.0  # voxels: the longest straight side in the outline of something round


class Mesh:
    """Vertices, faces and a color per face, in the model's axes (voxels)."""

    def __init__(self):
        self.verts, self.faces, self.colors = [], [], []

    def add(self, verts, faces, color):
        base = len(self.verts)
        self.verts += [[float(c) for c in p] for p in verts]
        self.faces += [[base + i for i in f] for f in faces]
        self.colors += [color] * len(faces)

    def extend(self, other):
        base = len(self.verts)
        self.verts += other.verts
        self.faces += [[base + i for i in f] for f in other.faces]
        self.colors += other.colors


def _flat_steps(half, r, middle):
    """Where the faces of a flat box are cut along an axis, from -1 to 1: three cuts across each round edge, and
    `middle` across what is between them."""
    t = min(r / half, 1.0)
    edge = [-1 + t * k / 3 for k in range(4)]
    flat = [edge[-1] + (2 - 2 * t) * k / middle for k in range(1, middle)]
    return edge + flat + [-x for x in reversed(edge)]


def rounded_box(half, r, n=None, flat=0):
    """Vertices and quads of a box with round edges around the origin.

    The faces of a cube are cut in n by n, and each point goes to the box shrunk by r and then r out again. That
    makes soft faces; with `flat` the cuts follow the round edges, and the faces between them stay flat."""
    r = max(min(r, *half), SHARP)
    n = n or max(3, min(8, round(max(half) / 2.5)))
    steps = [_flat_steps(h, r, flat) if flat else [-1 + 2 * k / n for k in range(n + 1)] for h in half]
    inner = [max(h - r, 0.0) for h in half]
    verts, faces, index = [], [], {}

    def vert(p):
        key = tuple(round(c, 6) for c in p)
        if key not in index:
            point = [p[a] * half[a] for a in range(3)]
            q = [max(-inner[a], min(inner[a], point[a])) for a in range(3)]
            d = [point[a] - q[a] for a in range(3)]
            m = math.sqrt(sum(x * x for x in d))
            d = [x / m * r for x in d] if m > 1e-9 else d
            index[key] = len(verts)
            verts.append([q[a] + d[a] for a in range(3)])
        return index[key]

    for axis in range(3):
        a, b = (axis + 1) % 3, (axis + 2) % 3
        for sign in (-1, 1):
            for i in range(len(steps[a]) - 1):
                for j in range(len(steps[b]) - 1):
                    quad = []
                    for di, dj in ((0, 0), (1, 0), (1, 1), (0, 1)):
                        p = [0.0, 0.0, 0.0]
                        p[axis] = sign
                        p[a] = steps[a][i + di]
                        p[b] = steps[b][j + dj]
                        quad.append(vert(p))
                    faces.append(quad if sign > 0 else quad[::-1])
    return verts, faces


def ellipsoid(half, rings=12, segments=20):
    """Vertices and faces of an ellipsoid around the origin."""
    verts, faces = [[0, 0, -half[2]]], []
    for i in range(1, rings):
        t = -math.pi / 2 + math.pi * i / rings
        for k in range(segments):
            a = 2 * math.pi * k / segments
            verts.append([half[0] * math.cos(t) * math.cos(a), half[1] * math.cos(t) * math.sin(a), half[2] * math.sin(t)])
    verts.append([0, 0, half[2]])
    top = len(verts) - 1
    for k in range(segments):
        faces.append([0, 1 + (k + 1) % segments, 1 + k])
    for i in range(rings - 2):
        for k in range(segments):
            a, b = 1 + i * segments + k, 1 + i * segments + (k + 1) % segments
            faces.append([a, b, b + segments, a + segments])
    last = 1 + (rings - 2) * segments
    for k in range(segments):
        faces.append([last + k, last + (k + 1) % segments, top])
    return verts, faces


def cylinder(half, r, segments=24, profile=6):
    """Vertices and faces of a cylinder along x, `half[0]` to each side, with radii `half[1]` and `half[2]` and its rims
    rounded by r."""
    r = max(min(r, half[0], half[1], half[2]), SHARP)
    ring = []                                    # (axial, radial scale) round the rounded rim
    for side in (-1, 1):
        for q in range(profile + 1):
            t = math.pi / 2 * q / profile
            if side < 0:
                ax, rad = -(half[0] - r) - r * math.cos(t), r * math.sin(t)
            else:
                ax, rad = (half[0] - r) + r * math.sin(t), r * math.cos(t)
            ring.append((ax, rad))
    ring = [(-half[0], 0.0)] + [(ax, (1.0, rad)) for ax, rad in ring] + [(half[0], 0.0)]
    verts, faces = [[-half[0], 0, 0]], []
    for ax, (one, rad) in ring[1:-1]:
        for k in range(segments):
            a = 2 * math.pi * k / segments
            ry, rz = half[1] - r + rad, half[2] - r + rad
            verts.append([ax, ry * math.cos(a), rz * math.sin(a)])
    verts.append([half[0], 0, 0])
    rows, top = len(ring) - 2, len(verts) - 1
    for k in range(segments):
        faces.append([0, 1 + k, 1 + (k + 1) % segments])
    for i in range(rows - 1):
        for k in range(segments):
            a, b = 1 + i * segments + k, 1 + i * segments + (k + 1) % segments
            faces.append([a, a + segments, b + segments, b])
    last = 1 + (rows - 1) * segments
    for k in range(segments):
        faces.append([last + k, top, last + (k + 1) % segments])
    return verts, faces


def _multiply(matrix, point):
    return [sum(matrix[i][j] * point[j] for j in range(3)) for i in range(3)]


def _pull_in(curve, half):
    """A function that moves the points of a shape outside `curve` onto it."""
    def size(point):
        d = [point[a] - curve.centre[a] for a in range(3)]
        along_x = curve.along_x[1] if d[0] > 0 else curve.along_x[0]
        return (abs(d[0] / curve.half[0]) ** along_x + abs(d[1] / curve.half[1]) ** curve.along_y
                + abs(d[2] / curve.half[2]) ** curve.along_z)

    towards = curve.centre
    if curve.keep:
        nearest = [min(max(curve.centre[a], -half[a]), half[a]) for a in range(3)]
        if size(nearest) < 1:
            towards = nearest

    def pull(point):
        if size(point) <= 1:
            return point

        def at(share):
            return [towards[a] + (point[a] - towards[a]) * share if a in curve.axes else point[a] for a in range(3)]

        low, high = 0.0, 1.0
        for _ in range(24):
            middle = (low + high) / 2
            if size(at(middle)) <= 1:
                low = middle
            else:
                high = middle
        return at(low)

    return pull


def _around(radius, least, facet):
    """How many sides a circle is made of: a multiple of four, and no fewer than `least`."""
    return max(least, 4 * math.ceil(math.tau * radius / facet / 4))


def shape_mesh(shape, mesh=None, facet=FACET):
    """Adds the mesh of a shape to `mesh`, or to a new one."""
    mesh = mesh or Mesh()
    half = [float(side) for side in shape.half]
    edge = max(shape.round, SHARP)
    if shape.kind == ELLIPSOID:
        around = _around(max(half), 20, facet)
        verts, faces = ellipsoid(half, around * 3 // 5, around)
    elif shape.kind == CYLINDER:
        verts, faces = cylinder(half, edge, _around(max(half[1:]), 24, facet))
    else:
        verts, faces = rounded_box(half, edge, 1 if edge == SHARP else None, shape.flat)
    pull = _pull_in(shape.curve, half) if shape.curve else None
    placed = []
    for point in verts:
        if pull:
            point = pull(point)
        if shape.shear is not None:
            point = _multiply(shape.shear, point)
        point = _multiply(shape.turn, point)
        placed.append([point[a] + shape.centre[a] for a in range(3)])
    mesh.add(placed, faces, shape.color)
    return mesh


def mesh_of(shapes, facet=FACET):
    """One mesh with every shape."""
    mesh = Mesh()
    for shape in shapes:
        shape_mesh(shape, mesh, facet)
    return mesh


def clip(verts, faces, planes):
    """Cuts a convex solid by `planes` and closes each cut with a flat cap.

    A plane is (axis, at, sign), and what stays is the side where `sign * (point[axis] - at) <= 0`. A block of the
    ground keeps this way its part of what runs on into the next one. Without anything left, both lists are empty."""
    for axis, at, sign in planes:
        d = [sign * (v[axis] - at) for v in verts]
        if max(d) <= 1e-9:
            continue
        if min(d) >= -1e-9:
            return [], []
        verts, cuts, out = list(verts), {}, []

        def cut(i, j):
            key = (min(i, j), max(i, j))
            if key not in cuts:
                t = d[i] / (d[i] - d[j])
                cuts[key] = len(verts)
                verts.append([verts[i][k] + (verts[j][k] - verts[i][k]) * t for k in range(3)])
            return cuts[key]

        on = set()
        for face in faces:
            kept = []
            for k, i in enumerate(face):
                j = face[(k + 1) % len(face)]
                if d[i] <= 1e-9:
                    kept.append(i)
                    if d[i] >= -1e-9:
                        on.add(i)
                if (d[i] < -1e-9 and d[j] > 1e-9) or (d[i] > 1e-9 and d[j] < -1e-9):
                    kept.append(cut(i, j))
            if len(kept) >= 3:
                out.append(kept)
        ring = list(on | set(cuts.values()))
        if len(ring) >= 3:
            a, b = (axis + 1) % 3, (axis + 2) % 3
            ca = sum(verts[i][a] for i in ring) / len(ring)
            cb = sum(verts[i][b] for i in ring) / len(ring)
            ring.sort(key=lambda i: math.atan2(verts[i][b] - cb, verts[i][a] - ca))
            out.append(ring if sign > 0 else ring[::-1])
        used = sorted({i for face in out for i in face})
        index = {i: n for n, i in enumerate(used)}
        verts, faces = [verts[i] for i in used], [[index[i] for i in face] for face in out]
    return verts, faces


def solid(shapes, planes=(), own=None, facet=FACET):
    """The mesh of the shapes, each cut by `planes` (see `clip`) and by the planes that `own(shape)` gives."""
    mesh = Mesh()
    for shape in shapes:
        part = shape_mesh(shape, None, facet)
        verts, faces = clip(part.verts, part.faces, list(planes) + list(own(shape) if own else ()))
        if faces:
            mesh.add(verts, faces, shape.color)
    return mesh


def block(low, high, color="#ffffff"):
    """A plain box between two corners, to cut with."""
    return prism([(low[0], low[1]), (high[0], low[1]), (high[0], high[1]), (low[0], high[1])], low[2], high[2], color)


def prism(outline, z0, z1, color, mesh=None):
    """An upright prism over a closed outline of (x, y) points, from z0 to z1: a patch of the ground, or what sinks one."""
    mesh = mesh or Mesh()
    n = len(outline)
    verts = [[x, y, z0] for x, y in outline] + [[x, y, z1] for x, y in outline]
    faces = [list(range(n))[::-1], list(range(n, 2 * n))]
    faces += [[k, (k + 1) % n, n + (k + 1) % n, n + k] for k in range(n)]
    mesh.add(verts, faces, color)
    return mesh


def outlines(inside, lo, hi, step=1.0, blur=1.2):
    """The closed outlines of the region of the square `lo` to `hi` where `inside(x, y)` holds.

    The region is sampled every `step` voxels, blurred by `blur` and traced half way, so its rim is a smooth curve and
    not a staircase. The border of the square counts as outside, so every outline closes."""
    n = int(round((hi - lo) / step)) + 1
    xs = [lo + i * step for i in range(n)]
    field = np.zeros((n + 2, n + 2))
    for i, x in enumerate(xs):
        for j, y in enumerate(xs):
            field[i + 1, j + 1] = 1.0 if inside(x, y) else 0.0
    if blur:
        radius = max(1, int(math.ceil(blur * 2 / step)))
        kernel = np.exp(-0.5 * (np.arange(-radius, radius + 1) * step / blur) ** 2)
        kernel /= kernel.sum()
        for axis in (0, 1):
            field = np.apply_along_axis(lambda row: np.convolve(row, kernel, mode="same"), axis, field)
        field[0, :] = field[-1, :] = field[:, 0] = field[:, -1] = 0
    segments = {}

    def at(i, j):
        return lo + (i - 1) * step, lo + (j - 1) * step

    def point(a, b):
        (i0, j0), (i1, j1) = a, b
        v0, v1 = field[i0, j0], field[i1, j1]
        t = (0.5 - v0) / (v1 - v0)
        p0, p1 = at(i0, j0), at(i1, j1)
        return (round(float(p0[0] + (p1[0] - p0[0]) * t), 6), round(float(p0[1] + (p1[1] - p0[1]) * t), 6))

    for i in range(n + 1):
        for j in range(n + 1):
            corners = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
            bits = [field[c] > 0.5 for c in corners]
            if all(bits) or not any(bits):
                continue
            # the edges of the square the outline crosses, walked with the inside on the left
            crossings = []
            for k in range(4):
                a, b = corners[k], corners[(k + 1) % 4]
                if bits[k] != bits[(k + 1) % 4]:
                    crossings.append((k, point(a, b)))
            if len(crossings) == 2:
                pairs = [(crossings[0], crossings[1])]
            else:                                     # a saddle: keep the inside joined
                pairs = [(crossings[0], crossings[1]), (crossings[2], crossings[3])] if bits[0] \
                    else [(crossings[1], crossings[2]), (crossings[3], crossings[0])]
            for (ka, pa), (kb, pb) in pairs:
                # going from the edge where inside turns outside to the one where it comes back
                if bits[ka]:
                    segments[pb] = pa
                else:
                    segments[pa] = pb
    loops = []
    while segments:
        start, nxt = segments.popitem()
        loop = [start, nxt]
        while nxt in segments:
            nxt = segments.pop(nxt)
            loop.append(nxt)
        if loop[-1] == loop[0]:
            loop.pop()
        if len(loop) >= 3:
            loops.append(loop)
    return loops
