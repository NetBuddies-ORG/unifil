"""Writes `ui/src/lib/models3d.gen.json` from `models.blend`, after any change made in Blender:

    blender -b tools/models3d/models.blend -P tools/models3d/export.py

Plain JSON and not glTF: the desktop security policy lets the page fetch nothing (`connect-src ipc:`), and a loader
would weigh more than the models. For each model and material: `p`, corners in tenths of a millimetre, three axes in
a row (X right, Y up, Z towards the room); `n`, their normals in hundredths; `i`, three corners per triangle.
"""

import json
import os

import bpy

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "..", "..", "ui", "src", "lib", "models3d.gen.json")


def export(obj):
    mesh = obj.evaluated_get(bpy.context.evaluated_depsgraph_get()).to_mesh()
    mesh.calc_loop_triangles()
    parts = {}
    for tri in mesh.loop_triangles:
        name = mesh.materials[tri.material_index].name
        part = parts.setdefault(name, {"p": [], "n": [], "i": [], "seen": {}})
        for loop in tri.loops:
            c = obj.scale * mesh.vertices[mesh.loops[loop].vertex_index].co
            n = mesh.corner_normals[loop].vector
            key = (*(round(v * 10000) for v in (c.x, c.z, -c.y)), *(round(v * 100) for v in (n.x, n.z, -n.y)))
            if key not in part["seen"]:
                part["seen"][key] = len(part["seen"])
                part["p"] += key[:3]
                part["n"] += key[3:]
            part["i"].append(part["seen"][key])
    return {name: {k: part[k] for k in "pni"} for name, part in sorted(parts.items())}


models = {o.name: export(o) for o in sorted(bpy.data.objects, key=lambda o: o.name) if o.type == "MESH"}
with open(OUT, "w", encoding="utf-8", newline="\n") as f:
    json.dump(models, f, separators=(",", ":"))
    f.write("\n")
print("exported", len(models), "models,", sum(len(p["i"]) // 3 for m in models.values() for p in m.values()), "triangles")
