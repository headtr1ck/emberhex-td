"""Renders the small faces beside the lines of a talk from the models of those who speak: assets/ui/who_*.png.

flatpak run org.blender.Blender --background --python-exit-code 1 --python $PWD/tools/faces.py [-- id ...]
"""
import math
import sys
from pathlib import Path

import bpy
from mathutils import Vector

ROOT = Path(__file__).resolve().parents[1]
# the model, its picture, how much of it is seen from its top down
FACES = {"reyes": ("who_engineer", 0.33), "nwosu": ("who_biologist", 0.38), "varga": ("who_captain", 0.33), "tally": ("who_tally", None)}
wanted = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else list(FACES)
SIZE = 192


def lamp(at, to, colour, power, size):
    light = bpy.data.lights.new("lamp", "AREA")
    light.color, light.energy, light.size = colour, power, size
    o = bpy.data.objects.new("lamp", light)
    bpy.context.collection.objects.link(o)
    o.location = at
    o.rotation_euler = (Vector(to) - Vector(at)).to_track_quat("-Z", "Y").to_euler()


def shine(stuff):
    """A thing of light, as the game's hologram.wesl has it: its greys turned into dark, cyan and white."""
    nodes, links = stuff.node_tree.nodes, stuff.node_tree.links
    picture = next((n for n in nodes if n.type == "TEX_IMAGE"), None)
    corners = nodes.new("ShaderNodeVertexColor")
    tone = nodes.new("ShaderNodeMix")
    tone.data_type, tone.blend_type = "RGBA", "MULTIPLY"
    tone.inputs[0].default_value = 1
    links.new(corners.outputs[0], tone.inputs[6])
    if picture:
        links.new(picture.outputs[0], tone.inputs[7])
    else:
        tone.inputs[7].default_value = (1, 1, 1, 1)
    ramp = nodes.new("ShaderNodeValToRGB")
    ramp.color_ramp.elements[0].color = (0.0, 0.02, 0.05, 1)
    ramp.color_ramp.elements[1].color = (0.85, 1.0, 1.0, 1)
    ramp.color_ramp.elements.new(0.45).color = (0.01, 0.36, 0.56, 1)
    links.new(tone.outputs[2], ramp.inputs[0])
    light = nodes.new("ShaderNodeEmission")
    links.new(ramp.outputs[0], light.inputs[0])
    links.new(light.outputs[0], next(n for n in nodes if n.type == "OUTPUT_MATERIAL").inputs[0])
    stuff.surface_render_method = "DITHERED"


for who in wanted:
    picture, high = FACES[who]
    model = ROOT / f"assets/models/{who}.glb"
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(model))
    frame = next((o for o in bpy.data.objects if o.type == "ARMATURE"), None)
    if frame and frame.animation_data:
        for track in frame.animation_data.nla_tracks:
            track.mute = track.name != "idle"
        frame.animation_data.action = None
    scene = bpy.context.scene
    scene.frame_set(1)
    seen = bpy.context.evaluated_depsgraph_get()
    points = []
    for o in bpy.data.objects:
        if o.type == "MESH" and not o.name.startswith("Icosphere"):
            shape = o.evaluated_get(seen)
            points += [shape.matrix_world @ v.co for v in shape.data.vertices]
    top = max(p.z for p in points)
    if high is None:
        # a thing of light: its head, without the rings
        shine(bpy.data.materials["voice"])
        face = next((o for o in bpy.data.objects if o.name.startswith("tally_face")), None)
        around = [face.matrix_world @ v.co for v in face.evaluated_get(seen).data.vertices]
        middle = Vector([(min(p[i] for p in around) + max(p[i] for p in around)) / 2 for i in range(3)])
        wide = 1.02 * (max(p.x for p in around) - min(p.x for p in around))
    else:
        head = [p for p in points if p.z > top - 0.25]
        middle = Vector(((min(p.x for p in head) + max(p.x for p in head)) / 2, 0, top - high / 2 + 0.015))
        wide = high
    eye = bpy.data.objects.new("eye", bpy.data.cameras.new("eye"))
    bpy.context.collection.objects.link(eye)
    eye.data.type, eye.data.lens = "PERSP", 85
    far = wide / (2 * math.tan(eye.data.angle / 2))
    eye.location = middle + Vector((0.22, 1, 0.03)).normalized() * far
    eye.rotation_euler = (middle - eye.location).to_track_quat("-Z", "Y").to_euler()
    scene.camera = eye
    lamp(middle + Vector((1.1, 1.3, 0.8)), middle, (1.0, 0.87, 0.72), 26, 0.6)
    lamp(middle + Vector((-1.2, 0.7, 0.2)), middle, (0.6, 0.8, 1.0), 9, 0.8)
    lamp(middle + Vector((-0.6, -1.2, 0.9)), middle, (0.5, 0.85, 1.0), 34, 0.5)
    world = scene.world = bpy.data.worlds.new("world")
    world.use_nodes = True
    world.node_tree.nodes["Background"].inputs[0].default_value = (0.10, 0.11, 0.16, 1)
    scene.render.engine = "BLENDER_EEVEE"
    scene.eevee.taa_render_samples = 64
    scene.view_settings.view_transform = "Standard"
    scene.render.film_transparent = True
    scene.render.resolution_x = scene.render.resolution_y = SIZE
    scene.render.image_settings.color_mode = "RGBA"
    scene.render.filepath = str(ROOT / f"assets/ui/{picture}.png")
    bpy.ops.render.render(write_still=True)
