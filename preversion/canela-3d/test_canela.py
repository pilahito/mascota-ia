import unittest
from pathlib import Path
from glb_canela import read, restore, validate, encode


class Canela(unittest.TestCase):
    def setUp(self):
        self.doc, self.binary = read(Path(__file__).parent / "modelos/zorrita.glb")

    def test_public(self):
        self.assertEqual(validate(self.doc), "linear")
        self.assertEqual(len(self.doc["skins"][0]["joints"]), 45)
        self.assertEqual(len(self.doc["meshes"]), 8)
        self.assertFalse(self.doc.get("images"))
        self.assertFalse(any("uri" in b for b in self.doc["buffers"]))
        self.assertIn("67100", self.doc["asset"]["copyright"])
        for word in ("panda", "ariako", "bambú", "67466", "/workspace/"):
            self.assertNotIn(word, str(self.doc).lower())

    def test_missing_factors(self):
        expected = encode(self.doc, self.binary)
        for mat in self.doc["materials"]:
            del mat["pbrMetallicRoughness"]["baseColorFactor"]
        with self.assertRaises(KeyError):
            validate(self.doc)
        restore(self.doc)
        self.assertEqual(validate(self.doc), "linear")
        for mat in self.doc["materials"]:
            if mat["name"] == "mat.skin.white":
                self.assertEqual(mat["pbrMetallicRoughness"]["baseColorFactor"], [.83,.55,.42,1])
        self.assertEqual(len(expected),len(encode(self.doc,self.binary)))

    def test_legacy(self):
        restore(self.doc, True)
        self.assertEqual(validate(self.doc), "legacy-srgb")
        skin = next(m for m in self.doc["materials"] if m["name"]=="mat.skin.white")
        red = skin["pbrMetallicRoughness"]["baseColorFactor"][0]
        self.assertAlmostEqual(((red + .055) / 1.055) ** 2.4, .83, places=10)
        old = encode(self.doc, self.binary)
        restore(self.doc, True)
        self.assertEqual(old, encode(self.doc, self.binary))
        restore(self.doc)
        self.assertEqual(validate(self.doc), "linear")

    def test_missing_clip(self):
        self.doc["animations"].pop()
        with self.assertRaises(ValueError):
            validate(self.doc)

    def test_unknown_material(self):
        self.doc["materials"][0]["name"] = "unknown"
        with self.assertRaises(KeyError):
            restore(self.doc)


if __name__ == "__main__":
    unittest.main()

