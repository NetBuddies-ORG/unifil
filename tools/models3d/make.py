"""Models the electrical objects and the furniture of the 3D view and saves them in `models.blend`.

Original work of the project: nothing here comes from a library or a manufacturer. Run it only to start again from
scratch, because it OVERWRITES what was changed by hand in `models.blend`:

    blender -b --factory-startup -P tools/models3d/make.py

To add or start again only some of them, and keep the rest as it is in the file:

    blender -b tools/models3d/models.blend -P tools/models3d/make.py -- sofa chair

Conventions, read by `export.py`: one object per model, named after it; metres, real size; Z up; the origin is where
the object is fixed (back of a wall plate, top of a ceiling light, foot of an appliance); the front looks at -Y.
Furniture stands on its centre, at its usual size (`SIZES` in `ui/src/lib/house.ts`), and is stretched from there.
Materials carry the names `ui/src/lib/House3d.svelte` colours.
"""

import math
import os
import sys

import bpy

HERE = os.path.dirname(os.path.abspath(__file__))
COLORS = {
    "plate": (0.93, 0.94, 0.95),
    "inset": (0.72, 0.75, 0.79),
    "dark": (0.12, 0.14, 0.17),
    "metal": (0.55, 0.58, 0.62),
    "body": (0.85, 0.87, 0.89),
    "glow": (1.0, 0.85, 0.45),
    "wood": (0.72, 0.55, 0.38),
    "fabric": (0.45, 0.53, 0.62),
    "linen": (0.93, 0.91, 0.86),
    "ceramic": (0.97, 0.97, 0.97),
    "worktop": (0.36, 0.36, 0.38),
    "paint": (0.35, 0.45, 0.55),
    "glass": (0.6, 0.78, 0.89),
}
CM = 0.01


def material(name):
    found = bpy.data.materials.get(name)
    if found:
        return found
    m = bpy.data.materials.new(name)
    m.diffuse_color = (*COLORS[name], 1)
    return m


def finish(obj, mat, bevel=0.0, smooth=False):
    obj.data.materials.clear()
    obj.data.materials.append(material(mat))
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
    if bevel:
        mod = obj.modifiers.new("bevel", "BEVEL")
        mod.width = bevel * CM
        mod.segments = 1
        bpy.ops.object.modifier_apply(modifier=mod.name)
    if smooth:
        bpy.ops.object.shade_auto_smooth(angle=math.radians(35))
        for mod in list(obj.modifiers):
            bpy.ops.object.modifier_apply(modifier=mod.name)
    return obj


def box(mat, w, d, h, x=0, y=0, z=0, bevel=0.0):
    """A box `w` wide, `d` deep, `h` high (cm), its centre at (x, y, z)."""
    bpy.ops.mesh.primitive_cube_add(size=1, location=(x * CM, y * CM, z * CM))
    obj = bpy.context.object
    obj.scale = (w * CM, d * CM, h * CM)
    return finish(obj, mat, bevel)


def disc(mat, r, depth, x=0, y=0, z=0, axis="y", r2=None, sides=20):
    """A cylinder (a cone when `r2`) along `axis`; `r` is the radius at the bottom, or at the back."""
    bpy.ops.mesh.primitive_cone_add(
        vertices=sides, radius1=r * CM, radius2=(r if r2 is None else r2) * CM, depth=depth * CM,
        location=(x * CM, y * CM, z * CM), rotation=(math.radians(90), 0, 0) if axis == "y" else (0, 0, 0))
    return finish(bpy.context.object, mat, smooth=True)


def ball(mat, r, x=0, y=0, z=0, squash=1.0):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=16, ring_count=8, radius=r * CM, location=(x * CM, y * CM, z * CM))
    bpy.context.object.scale = (1, 1, squash)
    return finish(bpy.context.object, mat, smooth=True)


def soft(mat, w, d, h, x=0, y=0, z=0, r=3.0, segments=2):
    """A box with round edges of radius `r`; its large faces stay flat."""
    obj = box(mat, w, d, h, x, y, z)
    bevel = obj.modifiers.new("bevel", "BEVEL")
    bevel.width, bevel.segments = r * CM, segments
    bpy.ops.object.modifier_apply(modifier=bevel.name)
    bpy.ops.object.shade_smooth()
    bpy.ops.object.modifier_apply(modifier=obj.modifiers.new("normals", "WEIGHTED_NORMAL").name)
    return obj


def loft(mat, rings, sides=24, dome=0.0, angle=40, first=True, last=True):
    """A skin over `rings`, from the first to the last, closed at both ends unless `first` or `last` is False; `dome`
    raises the middle of the last one.

    A ring is (z, w, d, y, square, back): its height, width, depth and centre, then how square it is, from 2 (an
    ellipse) to 12 (almost a rectangle); `back` is the same for its half towards +Y. The last three may be left out.
    """
    verts, faces = [], []
    if dome:
        # A smaller, rounder ring half way to the middle: without it the corners draw a cross on the top.
        z, w, d, *more = rings[-1]
        y, square = (*more, *(0, 2)[len(more):])[:2]
        rings = [*rings, (z + dome * 0.75, w * 0.55, d * 0.55, y, max(2, square * 0.45))]
        dome *= 0.25
    for z, w, d, *more in rings:
        y, square, back = (*more, *(0, 2, None)[len(more):])
        for i in range(sides):
            t = 2 * math.pi * (i + 0.5) / sides
            c, s = math.cos(t), math.sin(t)
            e = 2 / (back if back and s > 0 else square)
            verts.append((math.copysign(abs(c) ** e, c) * w / 2 * CM, (y + math.copysign(abs(s) ** e, s) * d / 2) * CM, z * CM))
    for k in range(len(rings) - 1):
        for i in range(sides):
            a, b = k * sides + i, k * sides + (i + 1) % sides
            faces.append((a, b, b + sides, a + sides))
    if first:
        faces.append(tuple(reversed(range(sides))))
    end = (len(rings) - 1) * sides
    if dome:
        verts.append((0, (rings[-1][3] if len(rings[-1]) > 3 else 0) * CM, (rings[-1][0] + dome) * CM))
        faces += [(end + i, end + (i + 1) % sides, len(verts) - 1) for i in range(sides)]
    elif last:
        faces.append(tuple(range(end, end + sides)))
    mesh = bpy.data.meshes.new("loft")
    mesh.from_pydata(verts, [], faces)
    obj = bpy.data.objects.new("loft", mesh)
    bpy.context.collection.objects.link(obj)
    bpy.ops.object.select_all(action="DESELECT")
    obj.select_set(True)
    bpy.context.view_layer.objects.active = obj
    finish(obj, mat)
    bpy.ops.object.shade_smooth()
    mesh.set_sharp_from_angle(angle=math.radians(angle))
    return obj


def cushion(mat, w, d, h, x=0, y=0, z=0, lean=0.0, square=7, edge=0.9):
    """A stuffed cushion, its centre at (x, y, z), leaning back by `lean` degrees; `edge` is how far its faces reach."""
    obj = loft(mat, [(-h * 0.42, w * edge, d * edge, 0, square), (-h * 0.2, w * 0.985, d * 0.985, 0, square),
                     (h * 0.2, w * 0.985, d * 0.985, 0, square), (h * 0.42, w * edge, d * edge, 0, square)],
               sides=20, dome=h * 0.08, angle=75)
    obj.rotation_euler = (math.radians(lean), 0, 0)
    obj.location = (x * CM, y * CM, z * CM)
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=False)
    return obj


def pipe(mat, r, points):
    """A round pipe through `points` (cm)."""
    curve = bpy.data.curves.new("pipe", "CURVE")
    curve.dimensions, curve.bevel_depth, curve.bevel_resolution, curve.use_fill_caps = "3D", r * CM, 1, True
    line = curve.splines.new("POLY")
    line.points.add(len(points) - 1)
    for p, at in zip(line.points, points):
        p.co = (*(v * CM for v in at), 1)
    obj = bpy.data.objects.new("pipe", curve)
    bpy.context.collection.objects.link(obj)
    bpy.ops.object.select_all(action="DESELECT")
    obj.select_set(True)
    bpy.context.view_layer.objects.active = obj
    bpy.ops.object.convert(target="MESH")
    return finish(bpy.context.object, mat, smooth=True)


def turned(obj, degrees, x=0, y=0, z=0):
    """`obj` turned around X, then moved: 90 makes its top face the room, 180 the floor."""
    obj.rotation_euler = (math.radians(degrees), 0, 0)
    bpy.ops.object.select_all(action="DESELECT")
    obj.select_set(True)
    bpy.context.view_layer.objects.active = obj
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=False)
    obj.location = (x * CM, y * CM, z * CM)
    return obj


def on_wall(mat, rings, x=0, y=0, z=0, **options):
    """A `loft` that grows from the wall (or from `y`) towards the room: in its rings, height is the distance to it."""
    return turned(loft(mat, rings, **options), 90, x=x, y=y, z=z)


def on_ceiling(mat, rings, x=0, y=0, **options):
    """A `loft` that grows from the ceiling downwards."""
    return turned(loft(mat, rings, **options), 180, x=x, y=y)


def frame(hole, square):
    """The plate of a wall device, 8 cm wide, with a hole that shows a recess; its back, on the wall, is left open."""
    return [on_wall("plate", [(0, 8, 8, 0, 14), (0.65, 8, 8, 0, 14), (0.95, 7.5, 7.5, 0, 14), (0.95, hole, hole, 0, square)],
                    first=False, last=False),
            on_wall("inset", [(0.95, hole, hole, 0, square), (0.25, hole - 0.3, hole - 0.3, 0, square)], first=False)]


def socket():
    # Belgian socket (type E): round well, two holes, earth pin above them.
    return [*frame(4.4, 2), disc("dark", 0.3, 0.2, x=-0.95, y=-0.35, sides=10), disc("dark", 0.3, 0.2, x=0.95, y=-0.35, sides=10),
            on_wall("metal", [(0.2, 0.5, 0.5), (1.2, 0.5, 0.5), (1.4, 0.3, 0.3)], z=1.05, sides=10, first=False)]


def insert(w=5.5, h=5.5):
    """The middle of a wall device, just in front of its plate."""
    return on_wall("body", [(0.3, w, h, 0, 14), (1.05, w, h, 0, 14), (1.2, w - 0.3, h - 0.3, 0, 14)], first=False, angle=30)


def data_socket():
    parts = [*frame(5.8, 14), insert()]
    for x in (-1.25, 1.25):
        # The opening of a network plug, its notch below, under a small label.
        parts += [box("dark", 1.5, 0.2, 1.1, x=x, y=-1.22, z=-0.3), box("dark", 0.7, 0.2, 0.4, x=x, y=-1.22, z=-1.0),
                  box("inset", 1.6, 0.2, 0.5, x=x, y=-1.2, z=1.5)]
    return parts


def rocker(x, w):
    r = on_wall("body", [(0, w, 5.5, 0, 14), (0.75, w, 5.5, 0, 14), (0.95, w - 0.3, 5.2, 0, 14)], first=False)
    return turned(r, 4, x=x, y=-0.5)


def switch():
    return [*frame(5.8, 14), rocker(0, 5.5)]


def switch_double():
    return [*frame(5.8, 14), rocker(-1.41, 2.68), rocker(1.41, 2.68)]


def dimmer():
    return [*frame(5.8, 14), insert(),
            on_wall("plate", [(1.2, 3.9, 3.9), (2.5, 3.7, 3.7), (2.8, 3.3, 3.3)], first=False),
            box("dark", 0.25, 0.2, 0.9, y=-2.82, z=1.0)]


def pushbutton():
    return [*frame(5.8, 14), insert(), on_wall("inset", [(1.2, 3.5, 3.5), (1.3, 3.4, 3.4)], first=False),
            on_wall("plate", [(1.3, 3, 3), (1.6, 3, 3), (1.75, 2.7, 2.7)], first=False),
            on_wall("glow", [(1.2, 0.5, 0.5), (1.35, 0.4, 0.4)], z=-2.1, sides=8, first=False)]


def detector():
    # A lens bulging out of its ring.
    return [*frame(5.8, 14), insert(), on_wall("inset", [(1.2, 5, 5), (1.5, 4.8, 4.8)], first=False),
            on_wall("plate", [(1.4, 4.4, 4.4), (2.2, 4.1, 4.1), (2.9, 3.3, 3.3), (3.3, 2.1, 2.1)], dome=0.2, first=False, angle=60)]


def wall_box():
    # Anything small on a wall: thermostat, intercom, keypad, bell.
    parts = [on_wall("plate", [(0, 12, 16, 0, 12), (2.4, 12, 16, 0, 12), (3, 11, 15, 0, 12)], first=False, angle=30),
             on_wall("dark", [(3, 8.6, 6, 0, 12), (3.15, 8.4, 5.8, 0, 12)], z=3, first=False)]
    parts += [on_wall("body", [(3, 1.9, 1.9), (3.35, 1.7, 1.7)], x=x, z=-3, sides=14, first=False) for x in (-2.9, 0, 2.9)]
    return parts + [box("inset", 5, 0.2, 0.35, y=-3.05, z=z) for z in (-5.4, -6.1)]


def board():
    # The door is left out, so that the breakers show.
    parts = [soft("body", 40, 9.4, 60, y=-4.7, r=1), on_wall("plate", [(9.3, 37, 57, 0, 20), (10.2, 37, 57, 0, 20), (10.5, 36.2, 56.2, 0, 20)], first=False, angle=15)]
    for z in (13, -9):
        parts += [box("dark", 31, 0.2, 9.4, y=-10.55, z=z), box("inset", 31, 0.2, 2, y=-10.55, z=z - 6.6)]
        # A wide residual current device, with its test button, then the breakers.
        for x, w in ((-12.4, 5.2), *((-8 + 3.0 * i, 2.7) for i in range(8))):
            parts += [box("plate", w, 1, 8.6, x=x, y=-11, z=z), box("body", w, 0.7, 4, x=x, y=-11.8, z=z),
                      box("dark", w * 0.55, 0.9, 1.2, x=x, y=-12.5, z=z + 0.7)]
        parts.append(box("glow", 1, 0.3, 0.8, x=-12.4, y=-12.25, z=z - 1.1))
    return parts


def light():
    # A black dome, light inside: down its inside, around the rim, up its outside.
    return [on_ceiling("dark", [(0, 10, 10), (1.6, 10, 10), (2.4, 8, 8)], first=False),
            disc("dark", 0.35, 43, z=-23.5, axis="z", sides=6),
            loft("linen", [(-47, 7, 7), (-49, 17, 17), (-52.5, 25, 25), (-60, 31.4, 31.4)], angle=60, last=False),
            loft("dark", [(-60, 31.4, 31.4), (-60.2, 32, 32), (-56, 30.4, 30.4), (-52, 26.2, 26.2), (-48.5, 18.4, 18.4), (-46.5, 8.2, 8.2), (-46, 4, 4)],
                 angle=60, first=False),
            disc("metal", 1.8, 4, z=-45.5, axis="z", sides=12), disc("dark", 1.6, 4, z=-49, axis="z", sides=10),
            ball("glow", 4.6, z=-55)]


def spot():
    return [on_ceiling("plate", [(0, 10, 10), (0.6, 10, 10), (1, 9.2, 9.2), (1, 7.6, 7.6), (0.4, 6.8, 6.8)], first=False, last=False),
            on_ceiling("glow", [(0.4, 6.8, 6.8), (0.6, 5, 5)], dome=0.1, first=False)]


def tube():
    parts = [turned(soft("body", 120, 7, 3.6, r=0.8), 0, z=-1.8), disc_x("glow", 1.5, 111, z=-5.4)]
    for x in (-57, 57):
        parts += [box("plate", 3, 3.6, 4.6, x=x, z=-5.2, bevel=0.6)]
    return parts


def disc_x(mat, r, length, z):
    bpy.ops.mesh.primitive_cylinder_add(vertices=16, radius=r * CM, depth=length * CM, location=(0, 0, z * CM),
                                        rotation=(0, math.radians(90), 0))
    return finish(bpy.context.object, mat, smooth=True)


def wall_light():
    # A black cylinder that lights the wall up and down.
    y = -7.5
    return [box("dark", 5, 3.4, 9, y=-1.7, bevel=0.4), loft("dark", [(-9, 8, 8, y), (-8.8, 8.6, 8.6, y), (8.8, 8.6, 8.6, y), (9, 8, 8, y)], first=False, last=False),
            loft("glow", [(9, 8, 8, y), (8.2, 7.4, 7.4, y)], first=False), turned(loft("glow", [(9, 8, 8, -y), (8.2, 7.4, 7.4, -y)], first=False), 180)]


def ceiling_detector():
    # A dark slot all around lets the smoke in.
    return [on_ceiling("plate", [(0, 11, 11), (1, 11.4, 11.4), (1.3, 11, 11)], first=False),
            on_ceiling("dark", [(1.2, 9.4, 9.4), (2, 9.4, 9.4)], first=False, last=False),
            on_ceiling("plate", [(1.9, 10.6, 10.6), (2.5, 10.2, 10.2), (3.2, 7.6, 7.6)], dome=0.2),
            disc("inset", 1, 0.3, z=-3.5, axis="z", sides=12), disc("glow", 0.3, 0.3, x=2.4, z=-3.4, axis="z", sides=8)]


def panel(mat, w, h, x=0, y=0, z=0, depth=2.0, border=0.0):
    """A door or a drawer front standing out of `y`; with a `border`, its middle is set back."""
    k = math.sqrt(2)  # four corners on a circle give a square 1 / sqrt(2) wide
    rings = [(0, w * k, h * k), (depth - 0.3, w * k, h * k), (depth, (w - 0.6) * k, (h - 0.6) * k)]
    if border:
        inner = ((w - 2 * border) * k, (h - 2 * border) * k)
        rings += [(depth, *inner), (depth - 0.8, inner[0] - 1, inner[1] - 1)]
    return on_wall(mat, rings, x=x, y=y, z=z, sides=4, first=False)


def handle(length, x=0, y=0, z=0, upright=False, r=0.7, out=3.0):
    """A bar held by its two ends."""
    a = length / 2
    ends = [(x, z - a), (x, z + a)] if upright else [(x - a, z), (x + a, z)]
    (x0, z0), (x1, z1) = ends
    return pipe("metal", r, [(x0, y, z0), (x0, y - out, z0), (x1, y - out, z1), (x1, y, z1)])


def leg(mat, x, y, h, top, foot):
    """A square leg, thinner at the foot."""
    k = math.sqrt(2)
    return turned(loft(mat, [(0, foot * k, foot * k), (h, top * k, top * k)], sides=4), 0, x=x, y=y)


def cabinet():
    """What the free-standing appliances share: a white box on a plinth, under a thin top."""
    return [box("dark", 55, 50, 5, y=3, z=2.5), soft("plate", 60, 57, 77, y=1.5, z=43.5, r=1), soft("plate", 60, 58, 2, y=1, z=84, r=0.7),
            box("dark", 58, 55, 1.2, y=1.5, z=82.5)]


def appliance():
    # No handle: the door opens by the groove under its black strip.
    return [*cabinet(), panel("dark", 59.4, 7, y=-26.8, z=78, depth=2.2), box("dark", 59, 1, 70, y=-27, z=43),
            panel("plate", 59.4, 65.5, y=-26.8, z=39, depth=2.4), box("glow", 5, 0.2, 1.2, y=-29.1, z=78),
            *[box("metal", 1, 0.2, 1, x=x, y=-29.1, z=78) for x in (-24, -21, 21, 24)]]


def laundry(ring, glass, dial):
    """A washing machine or a dryer: a wide round door, a black screen; `dial` is where the knob is."""
    y, z = -29.2, 37
    return [*cabinet(), panel("plate", 59.4, 76, y=-26.8, z=43.6, depth=2.4), panel("dark", 25, 7, x=-dial, y=-29.1, z=74.5, depth=0.3),
            box("glow", 6, 0.2, 1.2, x=-dial, y=-29.5, z=74.5),
            on_wall("metal", [(0, 7, 7), (1.6, 6.6, 6.6), (1.9, 6, 6)], x=dial, y=-29.1, z=74.5, sides=18, first=False),
            on_wall(ring, [(0, 48, 48), (1.6, 47, 47), (2.2, 45, 45), (2.2, 36, 36), (1.0, 34, 34)], y=y, z=z, first=False, last=False, sides=28),
            on_wall(glass, [(1.0, 34, 34), (1.8, 27, 27)], y=y, z=z, first=False, dome=0.7, sides=28, angle=60)]


def washer():
    return laundry("worktop", "dark", 14)


def dryer():
    # Told from the washing machine by its white door and by its knob, on the other side.
    parts = laundry("plate", "worktop", -14)
    return parts + [box("inset", 40, 0.3, 0.5, y=-29.3, z=z) for z in (8.4, 9.8, 11.2)]


def front(h, z, mat="linen"):
    """A flat front without a handle, for a kitchen unit."""
    return panel(mat, 59.6, h, y=-26, z=z, depth=2)


def hob_top(z):
    """The black glass of a hob, its four zones and its touch keys, on a top at `z`."""
    parts = [box("dark", 58, 51, 0.6, y=0.5, z=z + 0.3, bevel=0.2)]
    for x, y, r in ((-14, -7, 8), (14, -7, 10), (-14, 14, 10), (14, 14, 7)):
        parts += [loft("metal", [(z + 0.65, 2 * r, 2 * r), (z + 0.65, 2 * r - 0.9, 2 * r - 0.9)], sides=24, first=False, last=False)]
        parts[-1].location = (x * CM, y * CM, 0)
    return parts + [box("metal", 16, 0.5, 0.1, y=-21.5, z=z + 0.65), *[box("metal", 0.9, 0.9, 0.1, x=x, y=-21.5, z=z + 0.65) for x in (-14, -11, 11, 14)]]


def oven_front(z):
    """An oven in black glass, 59 cm high, its middle at `z`."""
    return [panel("dark", 59.4, 10.5, y=-26, z=z + 24, depth=2.2), panel("dark", 59.4, 46, y=-26, z=z - 5, depth=2.4),
            panel("worktop", 44, 26, y=-28.4, z=z - 8, depth=0.35), handle(50, y=-28.2, z=z + 13.5, r=0.8, out=3.4),
            box("glow", 7, 0.2, 2, y=-28.3, z=z + 24), *[on_wall("metal", [(0, 3.6, 3.6), (1.4, 3.3, 3.3)], x=x, y=-28.2, z=z + 24, sides=14, first=False) for x in (-22, 22)]]


def oven():
    # Built in under the worktop, without a hob.
    return [*kitchen_box(), *oven_front(55), front(11.5, 17), *worktop()]


def hob():
    # Set in the worktop, over two drawers: nothing of an oven.
    return [*kitchen_unit(), *hob_top(90)]


def cooker():
    # Free-standing: the oven and the hob in one.
    return [*cabinet(), *oven_front(52), panel("plate", 59.4, 14, y=-26.8, z=14, depth=2.4), *hob_top(85)]


def microwave():
    # On its wall shelf: a wide window on the left, the keys on the right, the only appliance of that shape.
    y = -36
    return [box("wood", 60, 38, 2.4, y=-19, z=-15.4, bevel=0.3), *[box("dark", 3, 3, 0.8, x=x, y=yy, z=-13.8) for x in (-21, 21) for yy in (-32, -6)],
            soft("worktop", 50, 34, 27, y=-18.5, z=0, r=1), panel("dark", 37.4, 25.6, x=-5.8, y=y + 0.6, depth=1.4),
            panel("worktop", 28, 16.5, x=-6.5, y=y - 0.8, depth=0.3), panel("dark", 11, 25.6, x=18.9, y=y + 0.6, depth=1.4),
            handle(20, x=11, y=y - 0.7, upright=True, r=0.6, out=2.6), box("glow", 7, 0.2, 2.6, x=18.9, y=y - 0.9, z=8.8),
            *[box("metal", 1.7, 0.2, 1.3, x=18.9 + 2.6 * i, y=y - 0.9, z=4.4 - 2.3 * j) for i in (-1, 0, 1) for j in range(3)],
            on_wall("metal", [(0, 5, 5), (1.3, 4.6, 4.6)], x=18.9, y=y - 0.8, z=-7.2, sides=18, first=False)]


def hood():
    # A flat hood under its duct; the lights are below.
    return [soft("metal", 60, 48, 4.5, y=-24, z=0, r=0.8), box("metal", 28, 26, 66, y=-13, z=35), box("dark", 50, 34, 0.4, y=-22, z=-2.4),
            *[box("glow", 8, 2.4, 0.4, x=x, y=-43, z=-2.4) for x in (-18, 18)], box("dark", 14, 0.3, 1.6, y=-48.1, z=0)]


def fridge():
    # Steel doors without handles: a groove between them, a screen on the upper one.
    parts = [box("dark", 56, 52, 5, y=3, z=2.5), soft("body", 60, 58, 175, y=2, z=92.5, r=1), box("dark", 58, 1, 172, y=-27.2, z=92)]
    return parts + [soft("metal", 60, 4.6, h, y=-29.8, z=z, r=0.8) for z, h in ((125, 109), (35, 60))] + [
        panel("dark", 12, 18, y=-32, z=142, depth=0.3), box("glow", 5, 0.2, 1.4, y=-32.4, z=146)]


def heater():
    # A flat panel off the wall, its thermostat behind a small screen.
    return [box("body", 66, 6, 36, y=-3.5), soft("plate", 80, 3.6, 50, y=-8.2, r=1.2), box("inset", 72, 0.2, 0.5, y=-10.05, z=-20.4), box("inset", 72, 0.2, 0.5, y=-10.05, z=-18.8),
            panel("dark", 9, 4.6, x=32, y=-10, z=19.5, depth=0.3), box("glow", 3.6, 0.2, 1.4, x=32, y=-10.4, z=19.5)]


def tank():
    # The flat kind, with a screen.
    y = -16
    return [loft("plate", [(-45, 40, 20, y, 5), (-43.6, 46.5, 26.5, y, 5), (-41, 50, 30, y, 5), (41, 50, 30, y, 5), (43.6, 46.5, 26.5, y, 5), (45, 40, 20, y, 5)], sides=32, angle=60),
            box("metal", 30, 3, 3, y=-1.5, z=26), box("metal", 30, 3, 3, y=-1.5, z=-26), *[pipe("metal", 1.1, [(x, y, -44), (x, y, -52)]) for x in (-9, 9)],
            panel("dark", 20, 6, y=-30.9, z=-27, depth=0.5), box("glow", 6, 0.2, 2, x=-4, y=-31.5, z=-27)]


def sideways(mat, rings, x=0, y=0, z=0, **options):
    """A `loft` lying along X, from left to right: in its rings, height is the distance from `x`."""
    obj = loft(mat, rings, **options)
    obj.rotation_euler = (0, math.radians(90), 0)
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=False)
    obj.location = (x * CM, y * CM, z * CM)
    return obj


def heat_pump():
    # The outdoor unit: a large fan behind its grille, on two feet.
    y, x, z = -9, -11, 45
    parts = [soft("plate", 88, 38, 72, y=11, z=44, r=1.6), *[box("dark", 6, 42, 8, x=i, y=11, z=4) for i in (-32, 32)],
             on_wall("dark", [(0, 60, 60), (0.6, 60, 60)], x=x, y=-7.9, z=z, sides=32, first=False),
             on_wall("metal", [(0, 13, 13), (1.6, 12, 12), (2, 10, 10)], x=x, y=y + 0.4, z=z, sides=16, first=False)]
    for r in (20, 26, 32, 38, 44, 50, 56):
        parts.append(on_wall("inset", [(0, r + 0.9, r + 0.9), (0.3, r + 0.9, r + 0.9), (0.3, r, r)], x=x, y=y, z=z, sides=24, first=False, last=False))
    for a in range(0, 180, 45):
        bar = box("inset", 59, 0.4, 0.9)
        bar.rotation_euler = (0, math.radians(a), 0)
        bpy.ops.object.transform_apply(location=False, rotation=True, scale=False)
        bar.location = (x * CM, (y - 0.4) * CM, z * CM)
        parts.append(bar)
    return parts + [box("inset", 0.5, 0.3, 68, x=23.5, y=-8.1, z=44), *[box("inset", 13, 0.3, 0.8, x=33.5, y=-8.1, z=16 + 2.4 * i) for i in range(5)],
                    box("dark", 9, 0.3, 3, x=33.5, y=-8.1, z=70)]


def battery():
    # Two flat modules one above the other, a light bar for the charge.
    parts = [box("dark", 56, 16, 6, y=21, z=3)]
    parts += [soft("plate", 62, 20, 50, y=20, z=z, r=2.4) for z in (31, 82)] + [soft("dark", 62, 20, 9, y=20, z=112, r=2)]
    return parts + [box("glow", 24, 0.4, 1.4, y=9.9, z=99), box("inset", 24, 0.3, 0.6, y=9.9, z=48), box("glow", 5, 0.3, 1.4, x=-22, y=9.9, z=112),
                    pipe("dark", 1.2, [(24, 24, 116), (24, 24, 126), (24, 30, 130)])]


def engine(x, y, z, r, length):
    """The finned body of an electric motor, lying along X from `x`, its fan cover and its terminal box."""
    d = 2 * r
    parts = [sideways("paint", [(0, d - 3, d - 3), (1, d, d), (length * 0.78, d, d)], x=x, y=y, z=z, last=False),
             sideways("dark", [(length * 0.78, d + 0.8, d + 0.8), (length * 0.96, d + 0.8, d + 0.8), (length, d - 4, d - 4)], x=x, y=y, z=z)]
    parts += [sideways("paint", [(at, d + 2, d + 2), (at + 0.8, d + 2, d + 2)], x=x, y=y, z=z) for at in [length * (0.1 + 0.092 * i) for i in range(7)]]
    return parts + [box("inset", 9, 9, 5, x=x + length * 0.42, y=y, z=z + r + 2.8, bevel=0.6)]


def motor():
    y, z = 10, 19
    return [box("dark", 44, 30, 3, y=y, z=1.5), *[box("paint", 5, 24, 8, x=x, y=y, z=6) for x in (-9, 8)], *engine(-15, y, z, 12, 36),
            sideways("metal", [(0, 9, 9), (3, 8, 8)], x=-18, y=y, z=z, sides=16), sideways("metal", [(0, 3.2, 3.2), (9, 3.2, 3.2)], x=-26, y=y, z=z, sides=12)]


def pump():
    # A motor that drives a round casing, water in at the side and out at the top.
    y, z = 10, 18
    return [box("dark", 52, 26, 3, y=y, z=1.5), box("metal", 7, 16, 9, x=-14, y=y, z=6), box("paint", 5, 18, 9, x=8, y=y, z=6), *engine(-7, y, z, 9, 31),
            sideways("metal", [(0, 18, 18), (1.6, 25, 25), (9, 25, 25), (11, 16, 16)], x=-19, y=y, z=z, sides=24),
            sideways("metal", [(0, 13, 13), (2, 13, 13), (2, 8, 8), (8, 8, 8)], x=-26, y=y, z=z, sides=16),
            turned(loft("metal", [(26, 8, 8), (40, 8, 8), (40, 13, 13), (42, 13, 13)], sides=16), 0, x=-14, y=y)]


def charger():
    # A wall box with a ring of light, its cable coiled under it, the plug on its holder.
    coil = [(9.5 * math.cos(math.radians(a)), -5 - 1.4 * (a // 360), -26 + 10.5 * math.sin(math.radians(a))) for a in range(90, 90 + 721, 30)]
    return [on_wall("plate", [(0, 22, 34, 0, 6), (8, 22, 34, 0, 6), (9.6, 20.4, 32.4, 0, 6)], first=False, angle=30, sides=28),
            on_wall("dark", [(9.6, 18, 29.6, 0, 6), (10.1, 17.4, 29, 0, 6)], first=False, sides=28),
            on_wall("glow", [(10.1, 10, 10), (10.5, 9.8, 9.8), (10.5, 8, 8), (10.1, 7.8, 7.8)], z=5, first=False, last=False),
            pipe("dark", 1.1, [(-4, -5, -15), (-3, -5, -15.6), *coil, (8, -6, -13), (8, -8, -9)]),
            on_wall("dark", [(9.6, 5, 5), (15, 5.4, 5.4), (16, 4.6, 4.6)], x=6, z=-9, sides=14, first=False)]


def device():
    # A fixed device with no shape of its own.
    return [soft("body", 30, 14, 40, y=-7, r=2), on_wall("plate", [(0, 25, 35, 0, 14), (0.8, 25, 35, 0, 14), (1.1, 24.4, 34.4, 0, 14)], y=-13.9, angle=30, first=False),
            panel("dark", 15, 7, y=-14.9, z=9, depth=0.3), on_wall("glow", [(0, 1.4, 1.4), (0.3, 1.2, 1.2)], y=-14.9, z=1, sides=10, first=False),
            *[box("inset", 14, 0.3, 0.6, y=-15.1, z=z) for z in (-9, -11, -13)]]


def bed(w, pillows):
    # A low frame that seems to float, against a padded headboard.
    n = round(w / 20)
    parts = [box("dark", w - 24, 160, 14, y=-6, z=7), soft("wood", w, 192, 12, y=-4, z=20, r=1), soft("plate", w - 6, 188, 20, y=-3, z=36, r=5)]
    parts += [box("fabric", w / n, 8, 100, x=-w / 2 + w / n * (i + 0.5), y=96, z=52, bevel=1.8) for i in range(n)]
    # The duvet falls over the mattress on three sides, the sheet is turned down over it, a throw lies on the foot.
    parts.append(loft("linen", [(29, w - 2, 132, -33, 16), (43, w - 1, 133, -33, 16), (48, w - 5, 129, -33, 14),
                                (50, w - 15, 119, -33, 10)], dome=1.5, angle=75))
    parts.append(loft("plate", [(30, w - 1, 24, 29, 14), (45, w - 0.4, 25, 29, 14), (50, w - 5, 22, 29, 10),
                                (51.6, w - 13, 15, 29, 8)], dome=0.4, angle=75))
    parts.append(loft("fabric", [(29.5, w - 0.8, 42, -66, 18), (43.5, w - 0.2, 42, -66, 18), (49, w - 4, 42, -66, 18), (51.6, w - 14, 41, -66, 18)], dome=0.8, angle=75))
    each = (w - 10) / pillows
    parts += [cushion("plate", each - 4, 44, 17, x=-(w - 10) / 2 + each * (i + 0.5), y=66, z=54, lean=20, square=5, edge=0.74)
              for i in range(pillows)]
    return parts


def bed_single():
    return bed(90, 1)


def bed_double():
    return bed(160, 2)


def sofa():
    # Slim arms, high on thin black legs; everything in one colour but two cushions.
    parts = [soft("fabric", 176, 84, 12, y=1, z=23, r=2), soft("fabric", 176, 16, 50, y=36, z=50, r=4)]
    parts += [soft("fabric", 14, 90, 40, x=x, z=37, r=4) for x in (-93, 93)]
    for x in (-43, 43):
        parts += [cushion("fabric", 85.6, 68, 18, x=x, y=-9, z=36, square=10, edge=0.95),
                  cushion("fabric", 84, 42, 18, x=x, y=20, z=62, lean=76, square=8, edge=0.93),
                  cushion("linen", 42, 42, 13, x=x * 1.55, y=6, z=61, lean=66, square=5, edge=0.72)]
    return parts + [disc("dark", 0.9, 18, x=x, y=y, z=9, axis="z", r2=1.3, sides=8) for x in (-92, 92) for y in (-37, 37)]


def table():
    # A thin top on two black steel frames.
    parts = [soft("wood", 160, 90, 3, z=73.5, r=0.8)]
    for x in (-58, 58):
        parts += [box("dark", 6, 3, 72, x=x, y=y, z=36) for y in (-36, 36)] + [box("dark", 6, 69, 2, x=x, z=71), box("dark", 6, 69, 2, x=x, z=1)]
    return parts


def chair():
    # A padded shell on four splayed legs.
    parts = [soft("linen", 40, 37, 5, y=-1.5, z=45, r=2.2), turned(soft("linen", 39, 4, 36, r=1.9), -8, y=15.2, z=63)]
    return parts + [pipe("wood", 1.2, [(x * 14, y * 13, 43.5), (x * 18.4, y * 18.4 + 0.2, 0.4)]) for x in (-1, 1) for y in (-1, 1)]


def wardrobe():
    # One flat door wide, opened by a long black profile; a wider wardrobe is several of them.
    return [box("dark", 60, 52, 5, y=3, z=2.5), box("wood", 60, 58, 195, y=1, z=102.5), panel("linen", 59.4, 193, y=-28, z=102.5, depth=2),
            box("dark", 1.4, 1.6, 120, x=27.4, y=-30.2, z=102.5)]


def kitchen_box(top=86):
    """A kitchen unit without its fronts nor its worktop; under a sink the box stops lower, at `top`. The black behind the
    fronts shows in the grooves that open them."""
    return [box("dark", 60, 48, 10, y=4, z=5), box("body", 60, 55.6, top - 10, y=2.2, z=(top + 10) / 2), box("dark", 59.8, 0.8, 76, y=-25.9, z=48)]


def worktop():
    return [box("dark", 60, 54, 2, y=3, z=87), box("worktop", 60, 60, 2, z=89)]


def kitchen_unit():
    return [*kitchen_box(), front(23, 71), front(46, 33.7), *worktop()]


def kitchen_sink():
    # The worktop leaves a hole for the bowl, and the box under it makes room.
    return [*kitchen_box(70), front(23, 71), front(46, 33.7), box("body", 60, 1, 18, y=29.5, z=79), box("dark", 60, 1, 4, y=-24.6, z=86),
            *[box("body", 1, 56, 18, x=x, y=2, z=79) for x in (-29.5, 29.5)],
            box("worktop", 60, 10, 2, y=-25, z=89), box("worktop", 60, 12, 2, y=24, z=89),
            box("worktop", 5, 38, 2, x=-27.5, y=-1, z=89), box("worktop", 5, 38, 2, x=27.5, y=-1, z=89),
            loft("metal", [(88.4, 51, 39, -1, 16), (87.6, 49, 37, -1, 14), (74, 48, 36, -1, 12), (72.4, 44, 32, -1, 9)], first=False),
            disc("dark", 2.8, 0.4, y=4, z=72.7, axis="z", sides=14), disc("dark", 2.4, 0.8, y=23, z=90.4, axis="z", sides=12),
            pipe("dark", 1.2, [(0, 23, 90), (0, 23, 116), (0, 22, 119), (0, 19, 120), (0, 4, 120), (0, 1.6, 119), (0, 1, 116), (0, 1, 110)]),
            pipe("dark", 0.6, [(0, 23, 97), (7, 23, 97)])]


def bathtub():
    # One block, narrower at the foot, with a thin rim; the ledge at the back carries the tap.
    return [loft("ceramic", [(0, 154, 62, 2, 7), (2, 156, 64, 2, 7), (48, 169, 74.4, 0, 9), (54, 170, 75, 0, 9), (55, 169.4, 74.4, 0, 9), (55, 161, 58, -5.4, 8),
                             (54, 160, 57, -5.4, 8), (28, 148, 49, -5.4, 6), (16, 136, 41, -5.4, 5), (13.4, 116, 30, -5.4, 4)], sides=32),
            disc("dark", 2.8, 0.6, y=-5.4, z=13.8, axis="z", sides=14), *tap(0, 30.4, 55, 18)]


def tap(x, y, z, reach):
    """A mixer tap standing at (x, y, z), its spout and its lever towards the front."""
    return [disc("dark", 2.6, 1, x=x, y=y, z=z + 0.5, axis="z", sides=12), disc("dark", 1.9, 11, x=x, y=y, z=z + 6, axis="z", sides=12),
            pipe("dark", 1.1, [(x, y, z + 7), (x, y - reach + 2, z + 9.5), (x, y - reach, z + 8)]),
            disc("dark", 2, 1.6, x=x, y=y, z=z + 12.6, axis="z", sides=12),
            box("dark", 1.6, 8, 0.8, x=x, y=y - 4.5, z=z + 13.2)]


def shower():
    # A flat slab with a long drain, a clear screen in a black frame, a rain head.
    return [loft("worktop", [(0, 90, 90, 0, 40), (2.6, 90, 90, 0, 40), (3.4, 88.6, 88.6, 0, 40)]), box("metal", 60, 5, 0.3, y=32, z=3.5), box("dark", 56, 0.8, 0.2, y=32, z=3.7),
            box("glass", 0.8, 86, 194, x=43.8, y=0, z=101), *[box("dark", 2, 2, 196, x=43.8, y=y, z=101) for y in (-43.8, 43.8)],
            *[box("dark", 2, 88, 2, x=43.8, z=z) for z in (199, 4.4)],
            pipe("dark", 1, [(0, 42, 108), (0, 42, 208), (0, 40, 211), (0, 36, 212), (0, 12, 212)]),
            loft("dark", [(207, 28, 28, 12), (208.2, 28, 28, 12), (208.6, 27, 27, 12)]), disc("dark", 1.4, 4, y=12, z=210, axis="z", sides=10),
            box("dark", 28, 5, 4, y=41, z=107, bevel=0.6)]


def wc():
    # Hung on the wall, nothing on the floor: the tank is in the casing, behind its black flush plate.
    def bowl(z, w, d):
        return (z, w, d, 20.5 - d / 2, 2.3, 7)
    return [box("linen", 38, 12, 80, y=26.5, z=40), box("wood", 38, 12, 2, y=26.5, z=81),
            loft("ceramic", [bowl(12, 13, 25), bowl(13.6, 20, 33), bowl(20, 27.5, 43), bowl(29, 33.5, 50), bowl(37, 36, 53), bowl(39, 36, 53), bowl(39.8, 35, 52.4)], angle=50),
            loft("plate", [(40, 35.4, 45, -9.4, 2.3, 6), (41, 36, 45.6, -9.4, 2.3, 6), (41.2, 35.4, 45, -9.4, 2.3, 6)]),
            loft("plate", [(41.6, 35.4, 45, -9.4, 2.3, 6), (42.6, 36, 45.6, -9.4, 2.3, 6), (43.4, 34.6, 44, -9.4, 2.3, 6)], dome=0.4),
            panel("dark", 23, 15, y=20.6, z=65, depth=0.9), *[panel("worktop", 9.6, 12, x=x, y=19.8, z=65, depth=0.4) for x in (-5.2, 5.2)]]


def washbasin():
    # A slab with a square bowl on a hung cabinet of two drawers, opened by the groove between them.
    return [box("wood", 58, 42, 24, y=1, z=62), box("dark", 57, 1, 24, y=-20.2, z=62), panel("wood", 59, 12, y=-20.4, z=67.2, depth=1.8), panel("wood", 59, 10, y=-20.4, z=54.6, depth=1.8),
            loft("ceramic", [(75, 59.6, 44.6, 0, 30), (85.4, 60, 45, 0, 30), (86, 59.2, 44.2, 0, 30), (86, 50, 28, -5, 12), (85, 49, 27, -5, 12), (78, 46, 24, -5, 9),
                             (76.6, 41, 20, -5, 7)], sides=28),
            disc("dark", 2.2, 0.4, y=-5, z=76.8, axis="z", sides=12), *tap(0, 16, 86, 15)]


def wheel(x, y):
    """A tyre, its rim and the dark arch around it, on the side of `x`."""
    out = math.copysign(1, x)
    parts = []
    for mat, r, wide, reach in (("dark", 34, 14, 88.6), ("dark", 31, 18, 89.2), ("metal", 20, 18, 89.8)):
        bpy.ops.mesh.primitive_cylinder_add(vertices=18, radius=r * CM, depth=wide * CM, location=(out * (reach - wide / 2) * CM, y * CM, (35 if r == 34 else 31) * CM),
                                            rotation=(0, math.radians(90), 0))
        parts.append(finish(bpy.context.object, mat, smooth=True))
    return parts


def car():
    # A small electric SUV. The body is a skin from the back to the front bumper: in its rings, "depth" is a height and
    # "y" its middle.
    parts = [on_wall("paint", [(-221, 156, 50, 68, 7), (-214, 170, 64, 64, 6), (-190, 178, 72, 61, 5), (-60, 179, 72, 60, 5), (90, 179, 70, 59, 5), (150, 178, 66, 57, 5),
                               (200, 172, 58, 54, 6), (215, 162, 48, 52, 6), (221, 150, 38, 51, 6)], angle=50),
             loft("glass", [(90, 162, 316, 50, 7), (122, 147, 262, 64, 7), (146, 130, 216, 74, 7)], first=False, last=False),
             loft("dark", [(145, 133, 222, 74, 7), (148.6, 128, 214, 74, 7), (151, 112, 192, 74, 6)], dome=1, angle=60)]
    for side in (-1, 1):
        # The pillars of the cabin, then its seats, a mirror, the lights.
        for (y0, ym, y1), (xa, xm, xb) in (((-94, -52, -22), (73, 66, 59)), ((194, 182, 170), (73, 66, 59)), ((44, 48, 52), (81, 73.4, 65))):
            parts.append(pipe("dark", 2.4, [(side * xa, y0, 90), (side * xm, ym, 122), (side * xb, y1, 146)]))
        parts += [box("dark", 46, 12, 56, x=side * 34, y=y, z=104, bevel=3) for y in (28, 116)]
        parts += [soft("dark", 18, 8, 10, x=side * 79.5, y=-66, z=99, r=2), soft("glow", 34, 14, 4.6, x=side * 56, y=-215.4, z=66, r=1.6)]
        parts += [*wheel(side * 80, -138), *wheel(side * 80, 138)]
    return parts + [soft("dark", 104, 6, 13, y=-221.4, z=42, r=2), box("plate", 46, 1, 10, y=-222, z=52), box("plate", 46, 1, 10, y=221.6, z=58),
                    soft("dark", 104, 6, 12, y=221.4, z=44, r=2), soft("inset", 140, 8, 4.6, y=218.4, z=82, r=1.6)]


def tv_unit():
    # Low and long: two doors, and an open niche between them for the boxes.
    return [box("dark", 150, 33, 6, y=2, z=3), box("wood", 160, 38, 2, y=1, z=7), soft("wood", 160, 40, 2, z=49, r=0.5),
            *[box("wood", 2, 38, 40, x=x, y=1, z=28) for x in (-79, -27, 27, 79)], box("dark", 156, 1, 40, y=19, z=28),
            box("wood", 52, 34, 1.6, y=2, z=28), *[panel("linen", 51.4, 39.4, x=x, y=-18, z=28, depth=2) for x in (-53.2, 53.2)]]


def tv():
    # 55 inches. Its origin is the middle of its lower edge; the bracket at the back touches the wall.
    return [soft("dark", 125, 3, 70.3, y=-3.4, z=35.15, r=0.5), box("dark", 80, 2.4, 40, y=-1, z=28), box("metal", 34, 5, 22, y=2.5, z=34),
            box("metal", 124, 0.2, 0.8, y=-4.95, z=1.2), box("glow", 1, 0.2, 0.3, y=-5, z=1.2)]


def garden_table():
    # Outside, on the terrace: slats on a thin dark frame.
    return [*[soft("wood", 160, 9.4, 2.6, y=-37.5 + i * 10.7, z=72.7, r=0.5, segments=1) for i in range(8)],
            *[box("dark", 146, 3, 4, y=y, z=69.4) for y in (-34, 34)], *[box("dark", 3, 70, 4, x=x, z=69.4) for x in (-71, 71)],
            *[box("dark", 4, 4, 68, x=x, y=y, z=34) for x in (-71, 71) for y in (-34, 34)]]


def garden_chair():
    # The seat looks at -Y, the back leans away from it.
    parts = [soft("wood", 46, 7.6, 2.2, y=-19 + i * 9, z=43, r=0.5, segments=1) for i in range(5)]
    parts += [soft("wood", 46, 2, 7.4, y=23 + i * 2, z=56 + i * 10, r=0.5, segments=1) for i in range(4)]
    for x in (-24, 24):
        parts += [pipe("dark", 1.3, [(x, -22, 0), (x, -22, 41), (x, 21, 41)]), pipe("dark", 1.3, [(x, 24, 0), (x, 20, 41), (x, 30, 90)]),
                  soft("wood", 4, 42, 2.2, x=x, y=0, z=64, r=0.6, segments=1), pipe("dark", 1.1, [(x, -18, 41), (x, -18, 63)])]
    return parts


def planter():
    # A square pot with its earth; the plant is drawn by `garden.ts`.
    return [loft("body", [(0, 34, 34, 0, 9), (3, 36, 36, 0, 9), (44, 44, 44, 0, 9), (46, 44, 44, 0, 9), (46, 39, 39, 0, 9), (40, 38, 38, 0, 9)], last=False),
            box("dark", 38, 38, 1, z=41)]


def mailbox():
    return [box("dark", 7, 7, 98, z=49, bevel=0.6), soft("paint", 34, 24, 32, z=112, r=2), box("dark", 25, 0.8, 3, y=-12.2, z=121),
            box("metal", 9, 0.8, 1.4, y=-12.3, z=108), soft("dark", 38, 28, 2, z=129, r=0.8, segments=1)]


MODELS = [socket, data_socket, switch, switch_double, dimmer, pushbutton, detector, wall_box, board, light, spot, tube,
          wall_light, ceiling_detector, appliance, washer, oven, fridge, heater, tank, device,
          bed_single, bed_double, sofa, table, chair, wardrobe, kitchen_unit, kitchen_sink, bathtub, shower, wc, washbasin,
          car, microwave, hob, cooker, hood, dryer,
          heat_pump, battery, pump, motor, charger, tv_unit, tv,
          garden_table, garden_chair, planter, mailbox]


def main():
    only = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else [m.__name__ for m in MODELS]
    unknown = set(only) - {m.__name__ for m in MODELS}
    if unknown:
        raise SystemExit("no such model: " + ", ".join(sorted(unknown)))
    whole = "--" not in sys.argv
    for o in list(bpy.data.objects):
        if whole or o.name in only:
            bpy.data.objects.remove(o, do_unlink=True)
    for i, build in enumerate(MODELS):
        if build.__name__ not in only:
            continue
        parts = build()
        bpy.ops.object.select_all(action="DESELECT")
        for p in parts:
            p.select_set(True)
        bpy.context.view_layer.objects.active = parts[0]
        bpy.ops.object.join()
        obj = bpy.context.object
        obj.name = obj.data.name = build.__name__
        # The origin at (0, 0, 0), where the object is fixed; then side by side, to be seen in Blender.
        bpy.context.scene.cursor.location = (0, 0, 0)
        bpy.ops.object.origin_set(type="ORIGIN_CURSOR")
        obj.location = (i % 7 * 1.5, i // 7 * 2.5, 0) if i < 21 else ((i - 21) % 5 * 3, 10 + (i - 21) // 5 * 6, 0)
    bpy.context.preferences.filepaths.save_version = 0
    bpy.ops.wm.save_as_mainfile(filepath=os.path.join(HERE, "models.blend"), compress=True)


main()
