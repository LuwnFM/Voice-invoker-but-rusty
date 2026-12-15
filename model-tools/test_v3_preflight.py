import io
from pathlib import Path
import tarfile
import tempfile
import unittest
from unittest.mock import patch
import re
import zipfile

from v3_preflight import audit, RemoteZip


class PreflightTest(unittest.TestCase):
    def test_range_reader_and_full_response_refusal(self):
        source = io.BytesIO()
        with zipfile.ZipFile(source, "w") as archive:
            archive.writestr("kit/nonsilence_phones.txt", "a0 a1")
        payload = source.getvalue()

        def mock_open(request, timeout):
            first, last = map(int, re.fullmatch(r"bytes=(\d+)-(\d+)", request.get_header("Range")).groups())
            response = io.BytesIO(payload[first:last + 1])
            response.status = 206
            response.headers = {"Content-Range": f"bytes {first}-{last}/{len(payload)}", "ETag": '"test"'}
            return response

        with patch("v3_preflight.urlopen", side_effect=mock_open):
            with io.BufferedReader(RemoteZip("https://example.invalid/kit.zip")) as reader:
                with zipfile.ZipFile(reader) as archive:
                    self.assertEqual(archive.read("kit/nonsilence_phones.txt"), b"a0 a1")

        response = io.BytesIO(payload)
        response.status = 200
        response.headers = {}
        with patch("v3_preflight.urlopen", return_value=response):
            with self.assertRaisesRegex(ValueError, "did not honor HTTP Range"):
                RemoteZip("https://example.invalid/kit.zip")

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
