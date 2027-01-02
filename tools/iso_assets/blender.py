"""Meshes as Blender objects, the scene of a sprite and its render. Needs Blender's Python or `pip install bpy`.

The camera is turned 45 degrees and raised 30, which shows tiles twice as wide as high. Blocks are lower than such a
camera shows a cube, so models are squeezed in height to land on the canvas to the pixel. There is no sun, only an even
white sky: what is left is the color, a little darker where pieces meet. The game lights it with the normal map.
"""
import math
import os
import tempfile
from pathlib import Path

import bpy  # first: it brings the next ones
import bmesh
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree

from .config import RenderConfig
from .finish import Finish
from .shapes import distance, upside_down
from .template import BLOCK_HEIGHT, FACINGS, TILE_WIDTH, VOXEL, canvas_size
from .tree import normal_path

SQUEEZE = math.sqrt(2 / 3)


def clear():
    """Empties Blender."""
    bpy.ops.wm.read_factory_settings(use_empty=True)


def add(mesh, finish=Finish(), name="model", cut=True, bare=False, formed=True, squeeze=SQUEEZE, materials=None):
    """An object with a mesh, cut at the ground if `cut`.

    `bare` is flat matte paint with flat faces. Without `formed`, `finish.form` is left for later: call it once the
    object has its last cut. `materials` are ready ones, by color.
    """
    data = bpy.data.meshes.new(name)
    data.from_pydata([(x, -y, z) for x, y, z in mesh.verts], [], mesh.faces)
    slots = {}
    for color in mesh.colors:
        if color not in slots:
            slots[color] = len(slots)
            data.materials.append((materials or {}).get(color) or finish.material(color, bare))
    data.polygons.foreach_set("material_index", [slots[color] for color in mesh.colors])
    edit = bmesh.new()
    edit.from_mesh(data)
    bmesh.ops.recalc_face_normals(edit, faces=edit.faces)
    if cut:
        everything = edit.verts[:] + edit.edges[:] + edit.faces[:]
        bmesh.ops.bisect_plane(edit, geom=everything, plane_co=(0, 0, 0), plane_no=(0, 0, 1), clear_inner=True)
    edit.to_mesh(data)
    edit.free()
    data.polygons.foreach_set("use_smooth", [not bare] * len(data.polygons))
    data.update()
    obj = bpy.data.objects.new(name, data)
    bpy.context.collection.objects.link(obj)
    if formed and not bare:
        finish.form(obj)
    obj.scale = (1, 1, squeeze)
    return obj


def bake(obj):
    """Applies the modifiers of an object for good."""
    baked = bpy.data.meshes.new_from_object(obj.evaluated_get(bpy.context.evaluated_depsgraph_get()))
    obj.modifiers.clear()
    old, obj.data = obj.data, baked
    bpy.data.meshes.remove(old)
    baked.polygons.foreach_set("use_smooth", [True] * len(baked.polygons))


def fuse(obj):
    """Joins the shapes of an object that touch in one solid, so there is no groove between them."""
    union = obj.modifiers.new("fuse", "BOOLEAN")
    union.operation, union.solver, union.operand_type = "UNION", "EXACT", "COLLECTION"
    union.use_self = True
    bake(obj)


def melt(obj, skin=0.8, smoothing=8):
    """Rebuilds an object as one closed skin and smooths it, so that its shapes read as one soft mass.

    `skin` is how fine it is, in voxels. Each face takes the color of the nearest shape.
    """
    source = BVHTree.FromPolygons([v.co[:] for v in obj.data.vertices], [p.vertices[:] for p in obj.data.polygons])
    colors = [p.material_index for p in obj.data.polygons]
    remesh = obj.modifiers.new("skin", "REMESH")
    remesh.mode, remesh.voxel_size, remesh.adaptivity = "VOXEL", skin, 0
    smooth = obj.modifiers.new("smooth", "SMOOTH")
    smooth.factor, smooth.iterations = 0.5, smoothing
    bake(obj)
    nearest = [source.find_nearest(p.center - p.normal * 0.3)[2] for p in obj.data.polygons]
    obj.data.polygons.foreach_set("material_index", [0 if n is None else colors[n] for n in nearest])
    obj.data.update()


def paint(obj, shapes=(), finish=Finish(), extra=None, only=None):
    """Gives each face the color of what is right under it.

    `extra(point)` decides first, with a color or `None`; then the last of `shapes` that holds the point;
    then it keeps its own. `only(polygon)` leaves the other faces alone.
    """
    data = obj.data
    slots = {material.name.split(".")[0].lower(): n for n, material in enumerate(data.materials)}

    def slot(color):
        if color.lower() not in slots:
            data.materials.append(finish.material(color))
            slots[color.lower()] = len(data.materials) - 1
        return slots[color.lower()]

    faces = [face for face in data.polygons if not only or only(face)]
    if not faces:
        return
    points = np.array([(face.center - face.normal * 0.6)[:] for face in faces])
    points[:, 1] *= -1
    index = np.array([face.material_index for face in faces])
    for shape in shapes:
        index[distance(shape, points) <= 0.05] = slot(shape.color)
    if extra:
        for n, point in enumerate(points):
            color = extra(point)
            if color:
                index[n] = slot(color)
    every = [face.material_index for face in data.polygons]
    for face, chosen in zip(faces, index):
        every[face.index] = int(chosen)
    data.polygons.foreach_set("material_index", every)
    data.update()


def carve(obj, mesh, finish=Finish(), operation="DIFFERENCE"):
    """Takes a solid out of an object, or with `"INTERSECT"` keeps only what is in it. The walls of the cut have its colors."""
    tool = add(mesh, finish, obj.name + "_tool", cut=False, formed=False)
    tool.hide_render = True
    cut = obj.modifiers.new("cut", "BOOLEAN")
    cut.operation, cut.object, cut.solver = operation, tool, "EXACT"
    cut.use_self = True
    cut.material_mode = "TRANSFER"
    bake(obj)
    data = tool.data
    bpy.data.objects.remove(tool)
    bpy.data.meshes.remove(data)


def join(obj, mesh, finish=Finish()):
    """Adds the faces of a mesh to an object."""
    other = add(mesh, finish, obj.name + "_more", cut=False, formed=False)
    with bpy.context.temp_override(active_object=obj, selected_editable_objects=[obj, other], object=obj,
                                   selected_objects=[obj, other]):
        bpy.ops.object.join()


def stage(tiles, config=RenderConfig()):
    """The camera, the canvas and the sky of a footprint."""
    scene = bpy.context.scene
    width, height = canvas_size(tiles)
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = config.samples
    scene.cycles.use_denoising = config.denoise
    scene.cycles.max_bounces = config.bounces
    scene.render.resolution_x, scene.render.resolution_y = width, height
    scene.render.resolution_percentage = 100
    scene.render.film_transparent = True
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGBA"
    scene.view_settings.view_transform = "Standard"
    scene.view_settings.look = "None"

    along, across, high = tiles
    level = math.cos(math.radians(30)) * math.sqrt(0.5)
    towards = Vector((level, -level, math.sin(math.radians(30))))
    quarter = TILE_WIDTH // 4
    apart, total = quarter * (along - across), quarter * (along + across) - BLOCK_HEIGHT * high - 2 * quarter
    centre = Vector(((total + apart) / 2 / VOXEL, -((total - apart) / 2 / VOXEL), 0))
    if config.front:
        towards, centre = Vector((1, 0, 0)), Vector((0, 0, config.front_middle))
    lens = bpy.data.cameras.new("camera")
    lens.type = "ORTHO"
    lens.ortho_scale = max(width, height) * math.sqrt(0.5) / VOXEL
    lens.clip_start, lens.clip_end = 1, 5000
    camera = bpy.data.objects.new("camera", lens)
    camera.location = centre + towards * 1500
    camera.rotation_euler = (-towards).to_track_quat("-Z", "Y").to_euler()
    scene.collection.objects.link(camera)
    scene.camera = camera

    world = bpy.data.worlds.new("sky")
    world.use_nodes = True
    sky = world.node_tree.nodes["Background"]
    sky.inputs["Color"].default_value = (1, 1, 1, 1)
    sky.inputs["Strength"].default_value = config.sky
    scene.world = world


def show_normals(obj, config=RenderConfig()):
    """Turns an object, and the scene, into a normal map: each pixel is `normal * 0.5 + 0.5`, untouched by light."""
    scene = bpy.context.scene
    for slot, material in enumerate(obj.data.materials):
        if material is None:
            material = bpy.data.materials.new("normals")
            material.use_nodes = True
            obj.data.materials[slot] = material
        tree = material.node_tree
        tree.nodes.clear()
        geometry = tree.nodes.new("ShaderNodeNewGeometry")
        scale = tree.nodes.new("ShaderNodeVectorMath")
        scale.operation = "MULTIPLY_ADD"
        for socket in (1, 2):
            scale.inputs[socket].default_value = (0.5, 0.5, 0.5)
        light = tree.nodes.new("ShaderNodeEmission")
        output = tree.nodes.new("ShaderNodeOutputMaterial")
        tree.links.new(geometry.outputs["Normal"], scale.inputs[0])
        tree.links.new(scale.outputs["Vector"], light.inputs["Color"])
        tree.links.new(light.outputs["Emission"], output.inputs["Surface"])
    scene.world.node_tree.nodes["Background"].inputs["Strength"].default_value = 0
    for lamp in [other for other in scene.objects if other.type == "LIGHT"]:
        bpy.data.objects.remove(lamp)
    scene.view_settings.view_transform = "Raw"
    scene.cycles.samples = config.normal_samples
    scene.cycles.use_denoising = False


def render_to(path):
    """Renders the scene as it is to a file."""
    path = Path(path).absolute()
    path.parent.mkdir(parents=True, exist_ok=True)
    bpy.context.scene.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)


def shoot(objects, tiles, sprite, config=RenderConfig()):
    """Renders the objects of the scene as a sprite, and then as its normal map, next to it."""
    stage(tiles, config)
    render_to(sprite)
    for obj in objects:
        show_normals(obj, config)
    render_to(normal_path(sprite))


def render(shapes, tiles, sprite, finish=Finish(), config=RenderConfig(), below=False):
    """Renders a model as a sprite with its normal map. With `below`, what water shows of it."""
    if below:
        shapes = [upside_down(shape, tiles[2]) for shape in shapes]
    clear()
    squeeze = 1 if config.front else SQUEEZE
    shoot([add(finish.mesh(shapes), finish, squeeze=squeeze)], tiles, sprite, config)


def render_sheet(poses, cell, target, facings=FACINGS, finish=Finish(), config=RenderConfig()):
    """Renders every pose, a list of shapes each, in every facing, as a sheet with its normal map.

    `cell` is the part of the canvas of one tile that is kept: left, top, width and height. A model looks along x.
    """
    from PIL import Image
    target = Path(target)
    target.parent.mkdir(parents=True, exist_ok=True)
    sheets = [None, None]
    with tempfile.TemporaryDirectory() as scratch:
        for column, shapes in enumerate(poses):
            clear()
            model = add(finish.mesh(shapes), finish)
            stage((1, 1, 1), config)
            _keep_only(cell, config.sheet_scale)
            for sheet in range(2):
                if sheet == 1:
                    show_normals(model, config)
                for row, facing in enumerate(facings):
                    turn = 360 / len(FACINGS) * FACINGS.index(facing) + 45
                    model.rotation_euler = (0, 0, math.radians(turn))
                    path = os.path.join(scratch, "cell.png")
                    render_to(path)
                    with Image.open(path) as drawn:
                        drawn = drawn.convert("RGBA")
                    if sheets[sheet] is None:
                        size = drawn.width * len(poses), drawn.height * len(facings)
                        sheets[sheet] = Image.new("RGBA", size)
                    sheets[sheet].paste(drawn, (column * drawn.width, row * drawn.height))
    sheets[0].save(target)
    sheets[1].save(normal_path(target))


def _keep_only(cell, percent):
    render = bpy.context.scene.render
    x, y, width, height = cell
    render.resolution_percentage = percent
    render.use_border = render.use_crop_to_border = True
    render.border_min_x, render.border_max_x = x / render.resolution_x, (x + width) / render.resolution_x
    render.border_min_y = 1 - (y + height) / render.resolution_y
    render.border_max_y = 1 - y / render.resolution_y


def export(meshes, folder, finish=Finish()):
    """Writes each mesh as `<name>.glb`, to look at it or go on with it in Blender. Lengths stay in voxels."""
    Path(folder).mkdir(parents=True, exist_ok=True)
    clear()
    materials = {color: finish.material(color) for color in sorted({color for mesh in meshes.values() for color in mesh.colors})}
    for name, mesh in meshes.items():
        obj = add(mesh, finish, name, cut=False, formed=False, squeeze=1, materials=materials)
        bpy.ops.object.select_all(action="DESELECT")
        obj.select_set(True)
        bpy.context.view_layer.objects.active = obj
        bpy.ops.export_scene.gltf(filepath=str(Path(folder).absolute() / (name + ".glb")), use_selection=True,
                                  export_format="GLB", export_apply=True)
        bpy.data.objects.remove(obj)
