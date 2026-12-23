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


def plate(w=8.0, h=8.0):
    return box("plate", w, 1.0, h, y=-0.5, bevel=0.25)


def socket():
    # Belgian socket (type E): round well, two holes, earth pin above them.
    return [plate(), disc("inset", 2.1, 0.12, y=-1.05), disc("dark", 0.28, 0.14, x=-0.95, y=-1.1),
            disc("dark", 0.28, 0.14, x=0.95, y=-1.1), disc("metal", 0.25, 1.0, y=-1.5, z=1.0)]


def data_socket():
    return [plate(), box("inset", 4.6, 0.2, 3.0, y=-1.05), box("dark", 1.5, 0.2, 1.3, x=-1.1, y=-1.12),
            box("dark", 1.5, 0.2, 1.3, x=1.1, y=-1.12)]


def rocker(x, w):
    r = box("body", w, 0.7, 5.4, x=x, y=-1.1, bevel=0.15)
    r.rotation_euler = (math.radians(5), 0, 0)
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=False)
    return r


def switch():
    return [plate(), rocker(0, 5.4)]


def switch_double():
    return [plate(), rocker(-1.4, 2.6), rocker(1.4, 2.6)]


def dimmer():
    return [plate(), disc("body", 2.1, 1.6, y=-1.7), box("dark", 0.3, 0.1, 1.2, y=-2.52, z=1.0)]


def pushbutton():
    return [plate(), disc("body", 1.7, 0.7, y=-1.3), disc("glow", 0.4, 0.2, y=-1.7)]


def detector():
    return [plate(), ball("body", 2.6, y=-1.4)]


def wall_box():
    # Anything small on a wall: thermostat, intercom, keypad, bell.
    return [box("plate", 12, 3, 16, y=-1.5, bevel=0.4), box("dark", 8, 0.2, 5, y=-3.05, z=3)]


def board():
    parts = [box("body", 40, 10, 60, y=-5, bevel=0.6), box("plate", 34, 0.6, 50, y=-10.2)]
    for z in (12, -8):
        parts.append(box("inset", 30, 0.4, 9, y=-10.6, z=z))
        for i in range(6):
            parts.append(box("dark", 1.6, 1.0, 2.4, x=-12.5 + 5 * i, y=-11.2, z=z))
    return parts


def light():
    return [disc("plate", 5, 2.5, z=-1.25, axis="z"), disc("dark", 0.35, 45, z=-24, axis="z", sides=6),
            disc("body", 16, 15, z=-53, axis="z", r2=5), ball("glow", 6, z=-59)]


def spot():
    return [disc("plate", 5, 1, z=-0.5, axis="z"), disc("glow", 3.6, 0.6, z=-1.2, axis="z")]


def tube():
    return [box("body", 120, 8, 4, z=-2, bevel=0.5), disc_x("glow", 1.6, 114, z=-5.4)]


def disc_x(mat, r, length, z):
    bpy.ops.mesh.primitive_cylinder_add(vertices=12, radius=r * CM, depth=length * CM, location=(0, 0, z * CM),
                                        rotation=(0, math.radians(90), 0))
    return finish(bpy.context.object, mat, smooth=True)


def wall_light():
    return [disc("plate", 5, 2, y=-1), box("metal", 1.5, 9, 1.5, y=-6), disc("glow", 5, 14, y=-11, axis="z", r2=7)]


def ceiling_detector():
    return [disc("plate", 5.5, 3, z=-1.5, axis="z", r2=6), disc("dark", 0.5, 0.3, x=3, z=-3.1, axis="z")]


def appliance():
    return [box("body", 60, 60, 85, z=42.5, bevel=1), box("inset", 54, 0.6, 9, y=-30.2, z=77),
            box("dark", 12, 0.8, 4, x=-17, y=-30.4, z=77)]


def washer():
    return [*appliance(), disc("metal", 19, 2, y=-31, z=40), disc("dark", 15, 1, y=-32, z=40)]


def oven():
    return [*appliance(), box("dark", 46, 0.8, 34, y=-30.4, z=42), box("metal", 44, 2, 2, y=-32, z=64)]


def fridge():
    return [box("body", 60, 62, 180, z=90, bevel=1.2), box("inset", 60.2, 62.4, 0.8, z=62),
            box("metal", 2, 3, 40, x=-24, y=-32, z=95), box("metal", 2, 3, 22, x=-24, y=-32, z=42)]


def heater():
    parts = [box("body", 80, 8, 50, y=-6, bevel=0.8)]
    parts += [box("inset", 3, 0.6, 40, x=-33 + 11 * i, y=-10.2) for i in range(7)]
    return parts


def tank():
    return [disc("body", 25, 90, y=-27, axis="z", sides=24), box("inset", 14, 1, 10, y=-52, z=-30)]


def device():
    # A fixed device with no shape of its own.
    return [box("body", 30, 15, 40, y=-7.5, bevel=0.8), box("inset", 20, 0.4, 8, y=-15.2, z=10)]


def bed(w, pillows):
    parts = [box("wood", w, 200, 22, z=19, bevel=1), box("wood", w, 5, 95, y=97.5, z=47.5, bevel=1),
             box("linen", w - 6, 190, 18, y=-1, z=39, bevel=3), box("fabric", w - 3, 130, 6, y=-32, z=47, bevel=2)]
    each = (w - 14) / pillows
    parts += [box("linen", each - 6, 38, 11, x=-(w - 14) / 2 + each * (i + 0.5), y=70, z=52, bevel=4) for i in range(pillows)]
    return parts


def bed_single():
    return bed(90, 1)


def bed_double():
    return bed(160, 2)


def sofa():
    parts = [box("fabric", 200, 88, 24, z=20, bevel=2), box("fabric", 200, 22, 78, y=34, z=43, bevel=4)]
    parts += [box("fabric", 20, 90, 54, x=x, z=33, bevel=4) for x in (-90, 90)]
    parts += [box("linen", 78, 62, 13, x=x, y=-10, z=38, bevel=3) for x in (-39.5, 39.5)]
    parts += [box("wood", 5, 5, 8, x=x, y=y, z=4) for x in (-90, 90) for y in (-36, 36)]
    return parts


def table():
    return [box("wood", 160, 90, 4, z=73, bevel=0.6)] + [
        box("wood", 6, 6, 71, x=x, y=y, z=35.5) for x in (-74, 74) for y in (-39, 39)]


def chair():
    parts = [box("wood", 40, 40, 3, z=45, bevel=0.6), box("wood", 38, 3, 26, y=19, z=76, bevel=0.6)]
    parts += [box("wood", 3.5, 3.5, 44, x=x, y=-17, z=22) for x in (-17, 17)]
    return parts + [box("wood", 3.5, 3.5, 85, x=x, y=18.2, z=42.5) for x in (-17, 17)]


def wardrobe():
    # One door wide; a wider wardrobe is several of them.
    return [box("wood", 60, 58, 200, y=1, z=100), box("plate", 58.5, 2, 192, y=-29, z=101, bevel=0.4),
            box("metal", 1.5, 2.5, 26, x=24, y=-31, z=100)]


def kitchen_base():
    return [box("dark", 60, 50, 10, y=3, z=5), box("body", 60, 56, 76, y=1, z=48),
            box("plate", 58.5, 2, 74, y=-28, z=48, bevel=0.4), box("metal", 26, 2, 1.5, y=-30, z=78)]


def kitchen_unit():
    return [*kitchen_base(), box("worktop", 60, 60, 4, z=88)]


def kitchen_sink():
    # The worktop leaves a hole for the bowl.
    return [*kitchen_base(), box("worktop", 60, 10, 4, y=-25, z=88), box("worktop", 60, 12, 4, y=24, z=88),
            box("worktop", 7, 38, 4, x=-26.5, y=-1, z=88), box("worktop", 7, 38, 4, x=26.5, y=-1, z=88),
            box("metal", 46, 38, 1, y=-1, z=86.6), disc("dark", 2.2, 0.4, y=-1, z=87.2, axis="z", sides=12),
            disc("metal", 1.3, 26, y=22, z=102, axis="z", sides=10), box("metal", 2, 18, 2, y=14, z=114)]


def bathtub():
    parts = [box("ceramic", 170, 75, 38, z=19, bevel=1)]
    parts += [box("ceramic", 170, 7, 18, y=y, z=47, bevel=1.5) for y in (-34, 34)]
    parts += [box("ceramic", 7, 75, 18, x=x, z=47, bevel=1.5) for x in (-81.5, 81.5)]
    return parts + [disc("metal", 2.4, 0.6, x=-60, z=38.3, axis="z", sides=12), box("metal", 3, 14, 3, x=-72, y=30, z=64),
                    disc("metal", 1.5, 10, x=-72, y=35, z=60, axis="z", sides=10)]


def shower():
    return [box("ceramic", 90, 90, 6, z=3, bevel=1), disc("metal", 4, 0.5, z=6.2, axis="z", sides=12),
            box("glass", 1, 90, 194, x=44.5, z=103), box("metal", 2, 2, 200, x=0, y=43, z=106),
            box("metal", 2, 24, 2, y=32, z=205), disc("metal", 9, 1.5, y=21, z=203, axis="z", sides=16)]


def wc():
    return [box("ceramic", 38, 18, 42, y=23.5, z=60, bevel=1.5), box("metal", 8, 5, 1, y=23.5, z=81.4),
            box("ceramic", 22, 40, 34, y=3, z=17, bevel=3), oval("ceramic", 18, 23, 8, y=-9.5, z=36),
            oval("plate", 18, 23, 3, y=-9.5, z=41.5)]


def oval(mat, rx, ry, h, y, z):
    bpy.ops.mesh.primitive_cylinder_add(vertices=20, radius=1, depth=h * CM, location=(0, y * CM, z * CM))
    bpy.context.object.scale = (rx * CM, ry * CM, 1)
    return finish(bpy.context.object, mat, smooth=True)


def washbasin():
    return [box("ceramic", 60, 45, 4, z=74, bevel=1), box("ceramic", 60, 6, 10, y=19.5, z=81, bevel=1),
            box("ceramic", 60, 5, 10, y=-20, z=81, bevel=1), box("ceramic", 5, 45, 10, x=-27.5, z=81, bevel=1),
            box("ceramic", 5, 45, 10, x=27.5, z=81, bevel=1), disc("metal", 1.8, 0.5, z=76.3, axis="z", sides=12),
            disc("metal", 1.3, 12, y=18, z=92, axis="z", sides=10), box("metal", 2, 12, 2, y=13, z=97),
            box("ceramic", 14, 14, 72, y=10, z=36, bevel=2)]


def car():
    parts = [box("paint", 176, 450, 50, z=50, bevel=9), box("dark", 166, 440, 12, z=26)]
    cabin = box("glass", 150, 230, 50, y=30, z=98)
    roof = box("paint", 124, 150, 5, y=36, z=124, bevel=2)
    # The cabin narrows towards the roof.
    for v in cabin.data.vertices:
        if v.co.z > 0:
            v.co.x *= 0.82
            v.co.y *= 0.66
    parts += [cabin, roof]
    for x in (-81, 81):
        for y in (-140, 135):
            for mat, radius, wide in (("dark", 32, 18), ("metal", 18, 18.6)):
                bpy.ops.mesh.primitive_cylinder_add(vertices=20, radius=radius * CM, depth=wide * CM,
                                                    location=(x * CM, y * CM, 32 * CM), rotation=(0, math.radians(90), 0))
                parts.append(finish(bpy.context.object, mat, smooth=True))
    return parts + [box("glow", 26, 2, 10, x=x, y=-224.4, z=56) for x in (-62, 62)]


MODELS = [socket, data_socket, switch, switch_double, dimmer, pushbutton, detector, wall_box, board, light, spot, tube,
          wall_light, ceiling_detector, appliance, washer, oven, fridge, heater, tank, device,
          bed_single, bed_double, sofa, table, chair, wardrobe, kitchen_unit, kitchen_sink, bathtub, shower, wc, washbasin,
          car]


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
