"""The cores that shimmering creatures carry: ten small jewels, each cut as its creature is built, all in one file
(`assets/models/cores.glb`), and a picture of each for the workshop and the field (`assets/ui/core_<id>.png`).

flatpak run org.blender.Blender --background --python-exit-code 1 --python $PWD/tools/models/cores.py

They stand upright, are seen from the front (they look at -y here), and reach about 0.5 from their middle. Every facet
has a normal of its own, by which the game gives it its colour (`pearl.wesl`): the file holds neither colours nor
pictures. What the heart of each glows in stands twice, here for the pictures and in `cores.rs` for the game.
"""
import math
from pathlib import Path

import bmesh
import bpy
from mathutils import Matrix, Vector

ROOT = Path(__file__).resolve().parents[2]
HEARTS = {
    "crawler": (1.0, 0.52, 0.16),
    "shellback": (0.45, 0.50, 1.0),
    "mender": (0.25, 1.0, 0.50),
    "spore": (1.0, 0.80, 0.25),
    "manta": (0.10, 0.80, 1.0),
    "skitterer": (1.0, 0.40, 0.18),
    "swarmling": (0.85, 1.0, 0.30),
    "magmite": (1.0, 0.16, 0.07),
    "brood": (1.0, 0.30, 0.70),
    "burrower": (0.65, 0.30, 1.0),
}


# mother-of-pearl
WHITE, AQUA, ROSE = (0.93, 0.95, 0.90), (0.16, 0.80, 0.84), (1.0, 0.32, 0.56)


def ring(n, radius, z, turn=0.0, deep=1.0):
    """Corners round the upright axis: `deep` is how far they reach to the front and the back."""
    return [(radius * math.sin(a), -radius * math.cos(a) * deep, z) for a in (math.tau * (i + turn) / n for i in range(n))]


def hull(points, place=Matrix()):
    b = bmesh.new()
    for p in points:
        b.verts.new(place @ Vector(p))
    new = bmesh.ops.convex_hull(b, input=b.verts)
    bmesh.ops.delete(b, geom=list({v for v in new["geom_interior"] + new["geom_unused"] if isinstance(v, bmesh.types.BMVert)}), context="VERTS")
    bmesh.ops.dissolve_limit(b, angle_limit=math.radians(1), verts=b.verts, edges=b.edges)
    bmesh.ops.recalc_face_normals(b, faces=b.faces)
    return b


def at(x, y, z, size=1.0, lean=0.0):
    return Matrix.Translation((x, y, z)) @ Matrix.Rotation(lean, 4, "Y") @ Matrix.Scale(size, 4)


def spindle(n, radius, low, high, deep=1.0):
    """The plain cut: a belt of facets, a table on top, and a point below."""
    return ring(n, radius, 0.06, 0, deep) + ring(n, radius * 0.97, -0.05, 0.5, deep) + ring(n, radius * 0.58, high, 0.5, deep) + [(0, 0, low)]


def screw():
    """A drill: three blades that wind down to its point. It is no hull, as it has hollows."""
    b = bmesh.new()
    levels = [(0.50, 0.10), (0.38, 0.36), (0.22, 0.38), (0.05, 0.33), (-0.12, 0.27), (-0.28, 0.20), (-0.42, 0.11)]
    rows = [[b.verts.new((r * math.sin(a), -r * math.cos(a), z)) for k in range(6) for a, r in ((math.tau * (k / 6 + i * 0.085), radius * (1 if k % 2 else 0.45)),)] for i, (z, radius) in enumerate(levels)]
    tip = b.verts.new((0, 0, -0.56))
    b.faces.new(rows[0])
    for a, c in zip(rows, rows[1:]):
        for i in range(6):
            j = (i + 1) % 6
            b.faces.new((a[i], a[j], c[i]))
            b.faces.new((a[j], c[j], c[i]))
    for i in range(6):
        b.faces.new((rows[-1][i], rows[-1][(i + 1) % 6], tip))
    bmesh.ops.recalc_face_normals(b, faces=b.faces)
    return [b]


CUTS = {
    # nothing special, as it says of itself
    "crawler": lambda: [hull(spindle(6, 0.40, -0.50, 0.32))],
    # a shield in steps, broad and low
    "shellback": lambda: [hull(ring(8, 0.50, -0.22) + ring(8, 0.47, -0.04, 0.5) + ring(8, 0.34, 0.16) + ring(8, 0.16, 0.28, 0.5) + ring(8, 0.34, -0.32, 0.5))],
    # round, and the same from all sides
    "mender": lambda: [hull(ring(5, 0.18, 0.40, 0) + ring(5, 0.36, 0.22, 0.5) + ring(5, 0.43, 0.02, 0) + ring(5, 0.43, -0.04, 0.5) + ring(5, 0.36, -0.22, 0) + ring(5, 0.18, -0.40, 0.5))],
    # a drop that hangs
    "spore": lambda: [hull(ring(7, 0.16, 0.44) + ring(7, 0.34, 0.26, 0.5) + ring(7, 0.37, 0.06) + ring(7, 0.22, -0.20, 0.5) + [(0, 0, -0.56)])],
    # wings
    "manta": lambda: [hull([(-0.58, 0, 0.16), (0.58, 0, 0.16), (0, 0, 0.30), (0, 0, -0.40), (-0.16, -0.14, 0.12), (0.16, -0.14, 0.12), (0, -0.16, -0.10), (-0.16, 0.14, 0.12), (0.16, 0.14, 0.12), (0, 0.16, -0.10), (-0.34, 0, -0.10), (0.34, 0, -0.10)])],
    # a splinter in a hurry
    "skitterer": lambda: [hull(ring(5, 0.15, 0.10) + ring(5, 0.14, -0.06, 0.5) + [(0, 0, 0.60), (0, 0, -0.60)], at(0, 0, 0, 1, math.radians(24)))],
    # never alone
    "swarmling": lambda: [hull(spindle(5, 0.40, -0.52, 0.34), at(*p)) for p in ((-0.25, 0.02, -0.16, 0.50, -0.25), (0.25, 0.02, -0.18, 0.46, 0.25), (0.0, -0.06, 0.22, 0.56, 0.0))],
    # a block, hewn roughly
    "magmite": lambda: [hull([(x * a, y * b, z * c) for x in (-1, 1) for y in (-1, 1) for z in (-1, 1) for a, b, c in ((0.37, 0.24, 0.14), (0.37, 0.14, 0.24), (0.14, 0.37, 0.24), (0.24, 0.37, 0.14), (0.24, 0.14, 0.37), (0.14, 0.24, 0.37))] + [(0.44, 0, 0), (-0.44, 0, 0), (0, 0.44, 0), (0, -0.44, 0), (0, 0, 0.44), (0, 0, -0.44)], Matrix.Rotation(math.radians(14), 4, "Y") @ Matrix.Rotation(math.radians(28), 4, "Z"))],
    # a large one with six small ones round it
    "brood": lambda: [hull(ring(6, 0.27, 0.0, 0, 1) + ring(6, 0.24, 0.18, 0.5) + ring(6, 0.24, -0.18, 0.5) + [(0, 0, 0.27), (0, 0, -0.27)])]
    + [hull(ring(4, 0.13, 0) + [(0, 0, 0.15), (0, 0, -0.15)], at(0.40 * math.sin(a), 0, 0.40 * math.cos(a), 1, a)) for a in (math.tau * i / 6 for i in range(6))],
    "burrower": screw,
}


def jewel(name):
    whole = bmesh.new()
    for part in CUTS[name]():
        mesh = bpy.data.meshes.new("part")
        part.to_mesh(mesh)
        whole.from_mesh(mesh)
    mesh = bpy.data.meshes.new(name)
    whole.to_mesh(mesh)
    o = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(o)
    return o


def pearl(heart):
    """What `pearl.wesl` does: each facet has its colour by where it looks, the heart shines through those that face us,
    and light falls on it from above and the left."""
    m = bpy.data.materials.new("pearl")
    m.use_nodes = True
    n, link = m.node_tree.nodes, m.node_tree.links.new
    normal = n.new("ShaderNodeNewGeometry").outputs["Normal"]

    def dot(*way):
        d = n.new("ShaderNodeVectorMath")
        d.operation = "DOT_PRODUCT"
        d.inputs[1].default_value = Vector(way).normalized()
        link(normal, d.inputs[0])
        return d.outputs["Value"]

    def fit(value, a, b, c, d):
        r = n.new("ShaderNodeMapRange")
        for i, x in enumerate((a, b, c, d)):
            r.inputs[i + 1].default_value = x
        link(value, r.inputs[0])
        return r.outputs[0]

    def mix(part, a, b, how="MIX"):
        x = n.new("ShaderNodeMix")
        x.data_type, x.blend_type = "RGBA", how
        for value, socket in ((part, x.inputs[0]), (a, x.inputs[6]), (b, x.inputs[7])):
            if isinstance(value, bpy.types.NodeSocket):
                link(value, socket)
            else:
                socket.default_value = value
        return x.outputs[2]

    ramp = n.new("ShaderNodeValToRGB")
    tones = [(0.0, ROSE), (0.22, WHITE), (0.42, AQUA), (0.62, WHITE), (0.80, ROSE), (1.0, AQUA)]
    while len(ramp.color_ramp.elements) < len(tones):
        ramp.color_ramp.elements.new(0.5)
    for e, (where, colour) in zip(ramp.color_ramp.elements, tones):
        e.position, e.color = where, (*colour, 1)
    link(fit(dot(0.8, 0.1, 0.55), -1, 1, 0, 1), ramp.inputs[0])
    facing = dot(0.1, -1.0, 0.25)
    colour = mix(fit(facing, 0.30, 0.95, 0.0, 1.0), ramp.outputs[0], (*heart, 1))
    light = fit(dot(-0.45, -0.45, 0.8), -0.5, 1.0, 0.14, 1.25)
    lit = mix(1.0, colour, light, "MULTIPLY")
    shine = n.new("ShaderNodeBsdfGlossy")
    shine.inputs["Roughness"].default_value = 0.15
    shine.inputs["Color"].default_value = (0.16, 0.16, 0.16, 1)
    glow, both = n.new("ShaderNodeEmission"), n.new("ShaderNodeAddShader")
    link(lit, glow.inputs["Color"])
    link(glow.outputs[0], both.inputs[0])
    link(shine.outputs[0], both.inputs[1])
    link(both.outputs[0], n["Material Output"].inputs["Surface"])
    return m


def portrait(o, name):
    scene = bpy.context.scene
    for other in scene.objects:
        other.hide_render = other.type == "MESH" and other != o
    o.data.materials.clear()
    o.data.materials.append(pearl(HEARTS[name]))
    scene.render.filepath = str(ROOT / f"assets/ui/core_{name}.png")
    bpy.ops.render.render(write_still=True)


def studio():
    scene = bpy.context.scene
    look = Vector((0.0, 1.0, -0.38)).normalized()
    camera = bpy.data.objects.new("camera", bpy.data.cameras.new("camera"))
    camera.data.type, camera.data.ortho_scale = "ORTHO", 1.26
    camera.location, camera.rotation_euler = look * -5, look.to_track_quat("-Z", "Y").to_euler()
    scene.collection.objects.link(camera)
    scene.camera = camera
    lamp = bpy.data.objects.new("lamp", bpy.data.lights.new("lamp", "SUN"))
    lamp.data.energy, lamp.data.angle = 3.0, 0.3
    lamp.rotation_euler = Vector((0.45, 0.45, -0.8)).to_track_quat("-Z", "Y").to_euler()
    scene.collection.objects.link(lamp)
    world = scene.world = bpy.data.worlds.new("world")
    world.use_nodes = True
    world.node_tree.nodes["Background"].inputs[0].default_value = (0.25, 0.30, 0.40, 1)
    scene.render.engine = "CYCLES"
    scene.cycles.samples = 64
    scene.render.film_transparent = True
    scene.render.resolution_x = scene.render.resolution_y = 128
    scene.view_settings.view_transform = "Standard"
    scene.render.image_settings.color_mode = "RGBA"


bpy.ops.wm.read_factory_settings(use_empty=True)
jewels = {name: jewel(name) for name in CUTS}
bpy.ops.export_scene.gltf(filepath=str(ROOT / "assets/models/cores.glb"), export_format="GLB", export_texcoords=False, export_materials="NONE", export_yup=True)
studio()
for name, o in jewels.items():
    print(f"{name}: {sum(len(p.vertices) - 2 for p in o.data.polygons)} triangles")
    portrait(o, name)
