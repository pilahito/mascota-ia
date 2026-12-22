"""Contrato de los dos perfiles chibi. No depende de bpy."""
import argparse
import json
import struct
from pathlib import Path

CLIPS = "Reposo Paseo Saludo Siesta Trabajando Espera Error Celebrar Lluvia".split()
PALETTE = {
    "mat.fur.tan": (.48,.28,.13),
    "mat.fur.brown": (.032,.014,.006),
    "mat.eyes.green": (.008,.04,.05),
    "mat.skin.white": (.83,.55,.42),
    "mat.leather.red": (.52,.095,.12),
    "mat.fur.black": (.022,.031,.055),
    "mat.hair.brown": (.09,.037,.023),
    "wep-iron": (.48,.28,.13),
    "mat.fur.fox.mane": (.79,.25,.075),
    "mat.fur.fox.white": (.93,.88,.79),
    "mat.eyes.red": (.026,.012,.008),
    "mat.leather.blue": (.025,.31,.32),
    "mat.totalWhite": (.98,.95,.89),
    "holeBlack": (.01,.01,.01),
    "mat.skin.brown": (.59,.29,.16),
    "mat.metal": (.48,.28,.13),
    "mat.leather.black": (.05,.07,.11),
}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def read(path):
    data = Path(path).read_bytes()
    magic, version, length, size, tag = struct.unpack_from("<4sIII4s", data)
    require((magic, version, length, tag) == (b"glTF", 2, len(data), b"JSON"), "Cabecera GLB inválida")
    binary = data[20+size:]
    n, kind = struct.unpack_from("<I4s", binary)
    require(kind == b"BIN\0" and n+8 == len(binary) and n % 4 == size % 4 == 0, "BIN inválido")
    return json.loads(data[20:20+size]), binary


def encode(doc, binary):
    raw = json.dumps(doc, separators=(",", ":"), allow_nan=False).encode()
    raw += b" " * (-len(raw) % 4)
    return struct.pack("<4sIII4s", b"glTF", 2, 20+len(raw)+len(binary), len(raw), b"JSON") + raw + binary


def color(name, legacy=False):
    def srgb(c):
        return 12.92*c if c <= .0031308 else 1.055*c**(1/2.4)-.055
    rgb = PALETTE[name]
    return [*(map(srgb, rgb) if legacy else rgb), 1.0]


def restore(doc, legacy=False):
    # No inferir el color desde el blanco predeterminado de algunos exportadores.
    for mat in doc["materials"]:
        pbr = mat.setdefault("pbrMetallicRoughness", {})
        pbr["baseColorFactor"] = color(mat["name"], legacy)
        pbr.update(roughnessFactor=.45, metallicFactor=0)
    doc["asset"].setdefault("extras", {})["mascotaColor"] = "legacy-srgb" if legacy else "linear"


def validate(doc):
    require([a["name"] for a in doc["animations"]] == CLIPS, "Clips ausentes, repetidos o desordenados")
    require(len(doc["skins"]) == 1 and len(doc["skins"][0]["joints"]) in (45,38), "Rig inesperado")
    require(len(doc["materials"]) == 9, "Se esperaban nueve materiales")
    mode = doc["asset"]["extras"]["mascotaColor"]
    require(mode in ("linear","legacy-srgb"), "Perfil desconocido")
    for mat in doc["materials"]:
        require(mat["pbrMetallicRoughness"]["baseColorFactor"] == color(mat["name"], mode=="legacy-srgb"), mat["name"])
    for clip in doc["animations"]:
        require(clip["channels"] and clip["samplers"], "Clip vacío")
        require(any(doc["accessors"][s["input"]]["count"] > 1 for s in clip["samplers"]), clip["name"])
    return mode


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("file", type=Path)
    parser.add_argument("--legacy-srgb", type=Path, metavar="COPIA")
    args = parser.parse_args()
    doc, binary = read(args.file)
    print(validate(doc), CLIPS)
    if args.legacy_srgb:
        restore(doc, True)
        validate(doc)
        with args.legacy_srgb.open("xb") as out:
            out.write(encode(doc, binary))

