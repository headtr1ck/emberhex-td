"""The core that a shimmering creature carries: a small jewel (`assets/models/core.glb`), and a picture of it for the
workshop and the field (`assets/ui/core.png`).

flatpak run org.blender.Blender --background --python-exit-code 1 --python $PWD/tools/models/core.py

It stands upright, is seen from the front (it looks at -y here), and reaches about 0.5 from its middle. Every facet has
a normal of its own, by which the game gives it its colour (`pearl.wesl`): the file holds neither colours nor pictures.
What its heart glows in stands twice, here for the picture and in `cores.rs` for the game.
"""
import math
from pathlib import Path

import bmesh
import bpy
from mathutils import Vector

ROOT = Path(__file__).resolve().parents[2]
HEART = (1.0, 0.52, 0.16)


# mother-of-pearl
WHITE, AQUA, ROSE = (0.93, 0.95, 0.90), (0.16, 0.80, 0.84), (1.0, 0.32, 0.56)


def ring(n, radius, z, turn=0.0):
    """Corners round the upright axis."""
    return [(radius * math.sin(a), -radius * math.cos(a), z) for a in (math.tau * (i + turn) / n for i in range(n))]


def jewel():
    """The plain cut: a belt of facets, a table on top, and a point below."""
    b = bmesh.new()
    for p in ring(6, 0.40, 0.06) + ring(6, 0.388, -0.05, 0.5) + ring(6, 0.232, 0.32, 0.5) + [(0, 0, -0.50)]:
        b.verts.new(p)
    bmesh.ops.convex_hull(b, input=b.verts)
    bmesh.ops.dissolve_limit(b, angle_limit=math.radians(1), verts=b.verts, edges=b.edges)
    bmesh.ops.recalc_face_normals(b, faces=b.faces)
    mesh = bpy.data.meshes.new("core")
    b.to_mesh(mesh)
    o = bpy.data.objects.new("core", mesh)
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
o = jewel()
bpy.ops.export_scene.gltf(filepath=str(ROOT / "assets/models/core.glb"), export_format="GLB", export_texcoords=False, export_materials="NONE", export_yup=True)
studio()
o.data.materials.append(pearl(HEART))
bpy.context.scene.render.filepath = str(ROOT / "assets/ui/core.png")
bpy.ops.render.render(write_still=True)
