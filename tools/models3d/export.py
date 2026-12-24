"""Writes `ui/src/lib/models3d.gen.json` from `models.blend`, after any change made in Blender:

    blender -b tools/models3d/models.blend -P tools/models3d/export.py

Not glTF: the desktop security policy lets the page fetch nothing (`connect-src ipc:`), and a loader would weigh more
than the models. The numbers are written as text, one string per list, that `ui/src/lib/models3d.ts` reads back: a third
of the weight of plain lists once compressed, and nothing is lost. Leaving out the faces that nobody sees was tried: the
file grew, because what is left repeats itself less.

For each model and material, four lists: the places, in tenths of a millimetre, one axis after the other (X right, Y up,
Z towards the room), each as its gap from the one before; the place of each corner; the normals of the corners, in
hundredths, written like the places; three corners per triangle. Places, corners and triangles are numbered in the order
they are first used, so that a number is most often "the next new one", written 0.
"""

import json
import os

import bpy

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "..", "..", "ui", "src", "lib", "models3d.gen.json")
# The same signs, in the same order, as in `models3d.ts`: the first 45 end a number, the next 45 say that it goes on.
DIGITS = " !#$%&()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[]^_abcdefghijklmnopqrstuvwxyz{|}"
assert len(DIGITS) == 90


def write(values):
    text = ""
    for v in values:
        v = -v * 2 - 1 if v < 0 else v * 2
        while v >= 45:
            text += DIGITS[45 + v % 45]
            v //= 45
        text += DIGITS[v]
    return text


def gaps(rows):
    """The three axes one after the other, each number as its gap from the one before."""
    return write(row[k] - (rows[i - 1][k] if i else 0) for k in range(3) for i, row in enumerate(rows))


class Ranks:
    """Numbers things in the order they come, and writes each as its gap from the next new number."""

    def __init__(self):
        self.of, self.gaps = {}, []

    def add(self, key):
        new = len(self.of)
        self.gaps.append(new - self.of.setdefault(key, new))


def export(obj):
    mesh = obj.evaluated_get(bpy.context.evaluated_depsgraph_get()).to_mesh()
    mesh.calc_loop_triangles()
    parts = {}
    for tri in mesh.loop_triangles:
        places, used = parts.setdefault(mesh.materials[tri.material_index].name, (Ranks(), Ranks()))
        for vertex, loop in zip(tri.vertices, tri.loops):
            c, n = obj.scale * mesh.vertices[vertex].co, mesh.corner_normals[loop].vector
            place = tuple(round(v * 10000) for v in (c.x, c.z, -c.y))
            corner = (place, tuple(round(v * 100) for v in (n.x, n.z, -n.y)))
            if corner not in used.of:
                places.add(place)
            used.add(corner)
    return {name: [gaps(list(places.of)), write(places.gaps), gaps([n for _, n in used.of]), write(used.gaps)]
            for name, (places, used) in sorted(parts.items())}, len(mesh.loop_triangles)


models, triangles = {}, 0
for o in sorted(bpy.data.objects, key=lambda o: o.name):
    if o.type == "MESH":
        models[o.name], count = export(o)
        triangles += count
with open(OUT, "w", encoding="utf-8", newline="\n") as f:
    json.dump(models, f, separators=(",", ":"))
    f.write("\n")
print("exported", len(models), "models,", triangles, "triangles")
