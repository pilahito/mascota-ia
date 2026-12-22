"""Importar una copia local desde Blender en segundo plano."""
import bpy, os, sys, tempfile, zipfile, shutil
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
from glb_canela import CLIPS, PALETTE, read, restore, encode, validate, require
require(bpy.app.background, 'Solo se admite Blender en segundo plano')
from mathutils import Vector, Matrix
from math import sin, cos, pi
D = bpy.data
C = bpy.context
ops = bpy.ops
ops.wm.read_factory_settings(use_empty=True)
s = C.scene

def build(fox):
    names = ('femmebody femmebody.001 hair.femme hair.fox hair.fox.eyes hair.fox.lear hair.fox.rear eyes.whide.flat.002' if fox else 'hommebody.001 hair.panda hair.panda.rear eye.express.001 mask.rogue.001 character.slim.feme.003').split()
    with D.libraries.load(source) as (a, b):
        b.objects = ['bones'] + names
    r, *parts = b.objects
    for o in b.objects:
        s.collection.objects.link(o)
        o.hide_viewport = False
        o.hide_render = False
        o.animation_data_clear()
    r.data.pose_position = 'REST'
    for p in r.pose.bones:
        p.custom_shape = None
        p.matrix_basis = Matrix.Identity(4)
        for c in list(p.constraints):
            p.constraints.remove(c)
    C.view_layer.update()
    for o, n in zip(parts, names):
        w = o.matrix_world.copy()
        o.parent = None
        o.matrix_world = w
        for m in o.modifiers:
            if m.type == 'SUBSURF':
                m.levels = m.render_levels = 2
            if m.type == 'ARMATURE':
                m.object = r
        for m in o.data.materials:
            c = PALETTE[m.name]
            m.use_nodes = True
            m.diffuse_color = (*c, 1)
            p = next((node for node in m.node_tree.nodes if node.type == 'BSDF_PRINCIPLED'), None)
            if p:
                p.inputs[0].default_value = (*c, 1)
                p.inputs['Roughness'].default_value = 0.45
        o.parent = r
        o.matrix_parent_inverse = r.matrix_world.inverted()
    C.view_layer.objects.active = r
    r.select_set(True)
    ops.object.mode_set(mode='EDIT')
    for side in 'LR':
        bones = r.data.edit_bones
        bones['legBone' + side].parent = bones['legBone' + side + '.002']
    ops.object.mode_set(mode='OBJECT')
    r.data.pose_position = 'POSE'
    root = D.objects.new('Canela' if fox else 'Bambú', None)
    s.collection.objects.link(root)
    r.parent = root
    root.location = (-3.55 if fox else 3.55, 0, 0.1)
    root.rotation_euler.z = 0.16 if fox else -0.18
    return (root, r, parts)

def rotate(r, n, axis, a):
    p = r.pose.bones[n]
    q = (r.matrix_local @ p.bone.matrix_local).to_quaternion()
    p.rotation_mode = 'QUATERNION'
    p.rotation_quaternion = q.inverted() @ Matrix.Rotation(a, 4, axis).to_quaternion() @ q

def pose(r, wave):
    for side, k in [('R', 1), ('L', -1)]:
        up = wave == k
        rotate(r, 'armBone' + side + '.001', 'Y', k * (-0.41 if up else 0.97))
        rotate(r, 'armBone' + side + '.002', 'Y', k * (-1.12 if up else 0.11))
    rotate(r, 'headBone', 'Y', wave * 0.075)

def place(actor, x, y, z, k, a):
    root, r, parts = actor
    root.location = (x, y, z + k * 0.1)
    root.scale = (k,) * 3
    root.rotation_euler.z = a

def act(actor, i, mode):
    root, r, parts = actor
    for p in r.pose.bones:
        p.matrix_basis = Matrix.Identity(4)
    phase = i * pi / 6
    pose(r, 0)
    for side, k in [('R', 1), ('L', -1)]:
        upper = 'armBone' + side + '.001'
        lower = 'armBone' + side + '.002'
        if mode == 'walk':
            rotate(r, 'legBone' + side + '.001', 'X', k * 0.39 * sin(phase))
            rotate(r, 'legBone' + side + '.002', 'X', 0.38 * max(0, k * cos(phase)))
            rotate(r, upper, 'Y', k * 1.03)
            rotate(r, lower, 'Z', 0.54 * sin(phase))
        if mode == 'wave' and k == (1 if actor == B else -1):
            rotate(r, upper, 'Y', -k * 0.43)
            rotate(r, lower, 'Y', -k * (1.12 + 0.36 * sin(phase)))
        if mode in ('game', 'fish'):
            rotate(r, upper, 'Z', -k * (1.3 if mode == 'game' else 1.49))
            rotate(r, lower, 'Z', -k * (0.75 if mode == 'game' else 1.35))
            rotate(r, 'handBone' + side, 'X', 0.17 * sin(i * 1.6 + k))
    rotate(r, 'headBone', 'Y', 0.065 * sin(phase * 0.5))
    C.view_layer.update()
    return [r.matrix_world @ r.pose.bones['handBone' + d].head for d in 'LR']
src, dst = sys.argv[sys.argv.index('--') + 1:]
dst = Path(dst)
require(dst.suffix.lower() == '.glb' and (not dst.exists()), 'Usa una ruta .glb nueva')
with tempfile.TemporaryDirectory() as tmp:
    source = os.path.join(tmp, 'model.blend')
    with zipfile.ZipFile(src) as z:
        name, = [n for n in z.namelist() if n.lower().endswith('.blend')]
        require(z.getinfo(name).file_size < 128 * 1024 * 1024, 'Archivo demasiado grande')
        fox = 'ninja' in name.lower()
        with z.open(name) as a, open(source, 'wb') as b:
            shutil.copyfileobj(a, b)
    actor = build(fox)
A = actor if fox else None
B = None if fox else actor
root, r, parts = actor
place(actor, 0, 0, 0, 0.082, 0)
s.render.fps = 24
s.frame_start = 1
s.frame_end = 49
clips = CLIPS
for a in list(D.actions):
    D.actions.remove(a)
r.animation_data_create()
for j, name in enumerate(clips):
    r.animation_data.action = D.actions.new(name)
    for i in range(49):
        t = i * pi / 24
        act(actor, i / 2, ['idle', 'walk', 'wave', 'idle', 'game', 'idle', 'idle', 'wave', 'idle'][j])
        if j == 0:
            rotate(r, 'headBone', 'Y', 0.055 * sin(t))
        if j == 3:
            rotate(r, 'headBone', 'X', 0.18 + 0.04 * cos(t))
        if j == 4:
            rotate(r, 'headBone', 'X', 0.12 + 0.05 * sin(2 * t))
        if j == 5:
            rotate(r, 'headBone', 'Z', 0.28 * sin(t))
        if j == 6:
            rotate(r, 'headBone', 'Z', 0.16 * sin(t * 4))
        if j == 7:
            for side, k in [('L', -1), ('R', 1)]:
                rotate(r, 'armBone' + side + '.001', 'Y', -k * (0.42 + 0.2 * sin(t * 3)))
                rotate(r, 'armBone' + side + '.002', 'Y', -k * 0.9)
        if j == 8:
            rotate(r, 'headBone', 'X', -0.19 + 0.035 * cos(t * 2))
        for p in r.pose.bones:
            p.keyframe_insert('rotation_quaternion', frame=i + 1)
r.animation_data.action = D.actions['Reposo']
C.view_layer.objects.active = r
for o in [root, r] + parts:
    o.select_set(True)
s.frame_set(1)
with tempfile.TemporaryDirectory() as temp:
    path = os.path.join(temp, 'export.glb')
    ops.export_scene.gltf(filepath=path, use_selection=True, export_apply=True, export_animation_mode='ACTIONS', export_force_sampling=True)
    doc, binary = read(path)
doc['animations'].sort(key=lambda a: CLIPS.index(a['name']))
doc['asset']['copyright'] = 'dokuro | CC BY 3.0 https://creativecommons.org/licenses/by/3.0/ | http://www.blendswap.com/blends/view/' + ('67100' if fox else '67466') + ' | MascotaIA adaptation'
restore(doc)
validate(doc)
require(len(doc['skins'][0]['joints']) == (45 if fox else 38), 'Rig equivocado')
with dst.open('xb') as output:
    output.write(encode(doc, binary))

