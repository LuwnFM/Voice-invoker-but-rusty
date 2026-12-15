import io
from pathlib import Path
import tarfile
import tempfile
import unittest
import zipfile

from v3_preflight import audit


class PreflightTest(unittest.TestCase):
    def test_inventory_and_hash_are_not_graph_validation(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            model = b"synthetic model"
            with tarfile.open(root / "v2.tar.gz", "w:gz") as archive:
                info = tarfile.TarInfo("model/am/final.mdl")
                info.size = len(model)
                archive.addfile(info, io.BytesIO(model))
            with zipfile.ZipFile(root / "kit.zip", "w") as archive:
                archive.writestr("kit/exp/final.mdl", model)
                archive.writestr("kit/db/nonsilence_phones.txt", "a0 a1\ng")
                archive.writestr("kit/db/lexicon.txt", "example g a1")
                archive.writestr("kit/compile-graph.sh", "exit 99")
            (root / "candidates.dic").write_text("глейсир g a1 sj\n", encoding="utf-8")
            report = audit(root / "v2.tar.gz", root / "kit.zip", root / "candidates.dic")
            self.assertTrue(report["acoustic_sha256_match"])
            self.assertEqual(report["base_phone_inventories"][0]["unknown"], ["sj"])
            self.assertFalse(report["graph_compiled"])
            self.assertTrue(report["review_required"])
            self.assertTrue(report["recipe_files"]["compile-graph.sh"])


if __name__ == "__main__":
    unittest.main()
