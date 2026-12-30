"""What every model is built from: shapes with bevelled edges, the few materials, export, pictures.

Models stand on z = 0 and face +y, which becomes Bevy's forward (-z) in the exported file. A hex
of the map is one unit across its flats.
"""
import math
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Matrix, Vector

ROOT = Path(__file__).resolve().parents[2]
MATERIALS = {
    # name: (colour, metallic, roughness, glow)
    "hull": ((0.30, 0.34, 0.42), 0.55, 0.42, 0),
    "dark": ((0.045, 0.055, 0.08), 0.6, 0.5, 0),
    "cyan": ((0.0, 0.55, 1.0), 0.0, 0.4, 2.2),
    "shell": ((0.10, 0.045, 0.085), 0.15, 0.32, 0),
    "flesh": ((0.055, 0.02, 0.04), 0.0, 0.6, 0),
    "orange": ((1.0, 0.16, 0.0), 0.0, 0.4, 2.5),
}


def start():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    for name, (colour, metallic, roughness, glow) in MATERIALS.items():
        m = bpy.data.materials.new(name)
        m.use_nodes = True
        s = m.node_tree.nodes["Principled BSDF"].inputs
        s["Base Color"].default_value = (*colour, 1)
        s["Metallic"].default_value = metallic
        s["Roughness"].default_value = roughness
        s["Emission Color"].default_value = (*colour, 1)
        s["Emission Strength"].default_value = glow


def pivot(name, at=(0, 0, 0), parent=None):
    """A point that the game turns or moves, with everything parented to it."""
    o = bpy.data.objects.new(name, None)
    bpy.context.collection.objects.link(o)
    o.location = at
    o.parent = parent
    return o


def add(bm, material, parent=None, bevel=0.0, smooth=False, matrix=None):
    if matrix is not None:
        bm.transform(matrix)
    if bevel:
        sharp = [e for e in bm.edges if len(e.link_faces) == 2 and e.calc_face_angle() > 0.5]
        bmesh.ops.bevel(bm, geom=sharp, offset=bevel, segments=3, profile=0.7, affect="EDGES")
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    mesh = bpy.data.meshes.new(material)
    for f in bm.faces:
        f.smooth = smooth
    bm.to_mesh(mesh)
    bm.free()
    mesh.materials.append(bpy.data.materials[material])
    o = bpy.data.objects.new(material, mesh)
    bpy.context.collection.objects.link(o)
    o.parent = parent
    return o


def rings(sections, sides, turn=0.0):
    """A closed shape through (z, radius) sections."""
    bm = bmesh.new()
    loops = []
    for z, r in sections:
        loops.append([
            bm.verts.new((r * math.cos(turn + 2 * math.pi * i / sides), r * math.sin(turn + 2 * math.pi * i / sides), z))
            for i in range(sides)
        ])
    for a, b in zip(loops, loops[1:]):
        for i in range(sides):
            j = (i + 1) % sides
            bm.faces.new((a[i], a[j], b[j], b[i]))
    bm.faces.new(reversed(loops[0]))
    bm.faces.new(loops[-1])
    return bm


def box(size, at=(0, 0, 0), taper=1.0):
    """A box; `taper` narrows its front (+y) end."""
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1)
    for v in bm.verts:
        k = taper if v.co.y > 0 else 1.0
        v.co = Vector((v.co.x * size[0] * k, v.co.y * size[1], v.co.z * size[2] * k)) + Vector(at)
    return bm


def between(a, b, r1, r2, sides=16):
    """A tapered rod from a to b."""
    a, b = Vector(a), Vector(b)
    bm = rings([(0, r1), ((b - a).length, r2)], sides)
    bm.transform(Matrix.Translation(a) @ (b - a).to_track_quat("Z", "Y").to_matrix().to_4x4())
    return bm


def dome(size, at, cut=-0.15, detail=(48, 28)):
    """The upper part of an ellipsoid: a shell plate."""
    bm = bmesh.new()
    bmesh.ops.create_uvsphere(bm, u_segments=detail[0], v_segments=detail[1], radius=1)
    bmesh.ops.bisect_plane(bm, geom=bm.verts[:] + bm.edges[:] + bm.faces[:], plane_co=(0, 0, cut), plane_no=(0, 0, 1), clear_inner=True)
    bmesh.ops.holes_fill(bm, edges=[e for e in bm.edges if e.is_boundary])
    bm.transform(Matrix.Translation(at) @ Matrix.Diagonal((*size, 1)))
    return bm


def finish(name, height=0.35, distance=2.6):
    out = ROOT / "assets/models" / f"{name}.glb"
    bpy.ops.export_scene.gltf(filepath=str(out), export_format="GLB", export_apply=True)
    triangles = sum(len(p.vertices) - 2 for o in bpy.data.objects if o.type == "MESH" for p in o.data.polygons)
    print(f"{name}: {triangles} triangles, {out.stat().st_size // 1024} KB")
    picture(name, height, distance)


def picture(name, height, distance):
    scene = bpy.context.scene
    ground = rings([(-0.12, 0.56), (0, 0.56)], 6, math.pi / 6)
    rock = bpy.data.materials.new("rock")
    rock.use_nodes = True
    rock.node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value = (0.075, 0.05, 0.12, 1)
    rock.node_tree.nodes["Principled BSDF"].inputs["Roughness"].default_value = 0.9
    tile = add(ground, "dark", bevel=0.02)
    tile.data.materials[0] = rock

    def light(at, energy, size, colour):
        data = bpy.data.lights.new("light", "AREA")
        data.energy, data.size, data.color = energy, size, colour
        o = bpy.data.objects.new("light", data)
        scene.collection.objects.link(o)
        o.location = at
        o.rotation_euler = (Vector((0, 0, height)) - Vector(at)).to_track_quat("-Z", "Y").to_euler()

    light((1.8, 2.2, 3.0), 110, 1.2, (1.0, 0.95, 0.9))
    light((-2.4, 0.6, 1.4), 45, 1.5, (0.5, 0.6, 1.0))
    light((0.5, -2.5, 2.0), 60, 1.0, (0.75, 0.6, 1.0))
    scene.world = bpy.data.worlds.new("world")
    scene.world.use_nodes = True
    scene.world.node_tree.nodes["Background"].inputs[0].default_value = (0.012, 0.01, 0.025, 1)
    camera = bpy.data.objects.new("camera", bpy.data.cameras.new("camera"))
    scene.collection.objects.link(camera)
    scene.camera = camera
    camera.data.lens = 60
    scene.render.engine = "CYCLES"
    scene.cycles.samples = 64
    scene.cycles.use_denoising = True
    scene.render.resolution_x = scene.render.resolution_y = 640
    scene.view_settings.view_transform = "AgX"
    # from the front, and from above as in the game
    for view, way in (("front", (0.62, 0.95, 0.5)), ("game", (0.0, -0.62, 1.0))):
        camera.location = Vector((0, 0, height)) + Vector(way).normalized() * distance
        camera.rotation_euler = (Vector((0, 0, height)) - camera.location).to_track_quat("-Z", "Y").to_euler()
        scene.render.filepath = str(ROOT / "target/previews" / f"{name}_{view}.png")
        bpy.ops.render.render(write_still=True)
