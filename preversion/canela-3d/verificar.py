"""Comprueba el GLB final con el importador real de Blender."""
import sys
from pathlib import Path
import bpy

sys.path.insert(0, str(Path(__file__).resolve().parent))
from glb_canela import read, validate, require, CLIPS

require(bpy.app.background, "Ejecutar en segundo plano")
path = Path(sys.argv[sys.argv.index("--")+1]).resolve()
doc, _ = read(path)
print("Color", validate(doc))
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=str(path))
scene = bpy.context.scene
rig, = [o for o in scene.objects if o.type == "ARMATURE"]
require(len(rig.pose.bones) == len(doc["skins"][0]["joints"]), "Esqueleto incompleto")
meshes = [o for o in scene.objects if o.type == "MESH" and o.find_armature() == rig]
require(len(meshes) == len(doc["meshes"]), "Malla desconectada")
print("Huesos", len(rig.pose.bones), "Mallas", len(meshes))
for name in CLIPS:
    action, = [a for a in bpy.data.actions if a.name.split("_")[0] == name]
    rig.animation_data.action = action
    frames = []
    for frame in (1, 5, 8, 14, 21):
        scene.frame_set(frame)
        deps = bpy.context.evaluated_depsgraph_get()
        coords = []
        for obj in meshes:
            mesh = obj.evaluated_get(deps)
            coords.extend(tuple(mesh.matrix_world @ v.co) for v in mesh.data.vertices)
        if frame == 1 and name == "Reposo":
            z = [v[2] for v in coords]
            print("Altura", max(z)-min(z), "Base", min(z))
            require(abs(min(z)) < .015 and .80 < max(z) < .9, "Escala incorrecta")
        frames.append(coords[::17])
    motion = max(abs(x-y) for f in frames[1:] for v,w in zip(frames[0], f) for x,y in zip(v,w))
    require(motion > .0001, "Malla estática en " + name)
    print(name, round(motion, 6))

