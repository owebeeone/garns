"""Exercise the public inventory writers without touching the reviewed corpus."""
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest


CORPUS = Path(__file__).resolve().parents[1] / "examples/public-applications"


class InventoryGenerators(unittest.TestCase):
    def test_reviewed_provider_and_selection_outputs(self):
        with tempfile.TemporaryDirectory() as tmp:
            workspace = Path(tmp)
            root = workspace / "garns/examples/public-applications"
            for app in ("tacticalrmm", "cape"):
                (root / app).mkdir(parents=True)
                for name in ("inventory.json", "mapping.json"):
                    shutil.copyfile(CORPUS / app / name, root / app / name)

            # The selector hashes an external license. Use a stand-in here so the
            # test needs no external checkout and still verifies the evidence path.
            license_path = "api/tacticalrmm/ee/LICENSE.md"
            license_file = workspace / "scratch/public-applications/tacticalrmm" / license_path
            license_file.parent.mkdir(parents=True)
            license_file.write_bytes(b"synthetic license evidence")
            for script, *args in (("mesh_provider_inventory.py",),
                                  ("select_inventory.py", "tacticalrmm"),
                                  ("select_inventory.py", "cape")):
                path = root / "tacticalrmm" / script
                shutil.copyfile(CORPUS / "tacticalrmm" / script, path)
                subprocess.run([sys.executable, "-I", "-B", str(path), *args],
                               cwd=root, check=True)

            for app, generated in (("tacticalrmm", "mesh-providers.garns"),
                                   ("cape", "application.garns")):
                for name in (generated, "inventory.json", "mapping.json"):
                    with self.subTest(app=app, output=name):
                        expected = (CORPUS / app / name).read_bytes()
                        if app == "tacticalrmm" and name == "inventory.json":
                            inventory = json.loads(expected)
                            source = next(item for item in inventory["source_repositories"]
                                          if item["id"] == app)
                            source["additional_license_evidence"] = [{
                                "path": license_path,
                                "sha256": hashlib.sha256(license_file.read_bytes()).hexdigest(),
                            }]
                            expected = (json.dumps(inventory, indent=2) + "\n").encode()
                        self.assertEqual((root / app / name).read_bytes(), expected)
