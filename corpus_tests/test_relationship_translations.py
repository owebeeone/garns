"""Public relationship mappings must retain their original target evidence."""
from collections import Counter
import json
from pathlib import Path
import unittest


ROOT = Path(__file__).resolve().parents[1] / "examples/public-applications"


class RelationshipTranslations(unittest.TestCase):
    def test_inherited_memberships_use_selected_joins(self):
        for app, expected in (("cape", 4), ("tacticalrmm", 6)):
            directory = ROOT / app
            source = (directory / "persistence.garns").read_text()
            models = json.loads((directory / "mapping.json").read_text())["models"]
            seen = 0
            for entry in models:
                owner = entry.get("target", {}).get("declaration")
                if owner not in {"FrameworkUserRow", "PermissionsMixinRow", "AbstractUserRow"}:
                    continue
                for field, member in (("groups", "group"), ("user_permissions", "permission")):
                    fact = entry["fields"][field]
                    self.assertEqual(fact["navigation_kind"], "through")
                    self.assertEqual(fact["target"]["declaration"], "navigate_User_" + field)
                    self.assertIn(f"where exists User_{field} edge where edge.user == owner", source)
                    self.assertIn(f"unique(user, {member})", source)
                    self.assertNotIn(f"identity {field}: set[", source)
                    seen += 1
            self.assertEqual(seen, expected)

    def test_source_targets_and_carriers(self):
        kinds = Counter()
        for app in ("tacticalrmm", "openedx"):
            directory = ROOT / app
            inventory = json.loads((directory / "inventory.json").read_text())
            models = {m["id"]: m for m in inventory["models"]}
            for entry in json.loads((directory / "mapping.json").read_text())["models"]:
                for name, field in entry["fields"].items():
                    fact = field.get("source_relationship")
                    if not fact:
                        continue
                    source = next(f for f in models[entry["source"]]["fields"] if f["name"] == name)
                    target = source["relationship"]["target"]
                    self.assertEqual(fact["kind"], source["source_type"])
                    kinds[fact["kind"]] += 1
                    dest = entry["target"]
                    text = (directory / dest["file"]).read_text()
                    if fact["kind"] == "ManyToManyField":
                        self.assertEqual(target["reference"], fact["target"])
                        self.assertIn("where exists " + fact["through"], text)
                        self.assertIn("query " + fact["inverse"], text)
                        continue
                    self.assertEqual(target, fact["target"])
                    carrier = "identity[" + fact["endpoint"] + "]"
                    if source["nullable"]:
                        carrier = "optional[" + carrier + "]"
                    self.assertEqual(field["carrier"], carrier)
                    body = text.split("record " + dest["declaration"] + " {", 1)[1].split("\n    }", 1)[0]
                    self.assertIn(name + ":" + carrier, "".join(body.split()))
        self.assertEqual(kinds, {"ForeignKey": 40, "OneToOneField": 11, "ManyToManyField": 1})

    def test_course_keys(self):
        root = ROOT / "openedx"
        schema = (root / "schema-edx-platform-10.garns").read_text()
        self.assertIn("resource CourseOverviewRows of CourseOverview { identity(id)", " ".join(schema.split()))
        self.assertIn("id: Valid_CourseOverview_id_Length key", schema)
        self.assertIn("intent Valid_CourseOverview_id_Length: Text", schema)
        count = 0
        for model in json.loads((root / "mapping.json").read_text())["models"]:
            for field in model["fields"].values():
                endpoint = field.get("source_relationship", {}).get("endpoint", "")
                if not endpoint.endswith(".CourseOverviewRows"):
                    continue
                count += 1
                optional = field["carrier"].startswith("optional[")
                stored = "optional<Text>" if optional else "Text"
                self.assertEqual(field["relationship_policy"]["stored_carrier"], stored)
                provider = field["field_provider"]
                source = "".join((root / provider["file"]).read_text().split())
                self.assertIn("module" + provider["module"] + "{", source)
                arg = "optional[Text]" if optional else "Text"
                contract = f"F.DjangoFieldContract[{arg},{arg}]as"
                self.assertIn(contract + provider["instance"], source)
        self.assertEqual(count, 4)
