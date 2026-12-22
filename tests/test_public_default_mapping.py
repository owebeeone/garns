"""Source defaults and host responsibilities in the public translations."""
import json
from pathlib import Path
import unittest


ROOT = Path(__file__).resolve().parents[1] / "examples" / "public-applications"


def models(app, file="mapping"):
    key = "id" if file == "inventory" else "source"
    rows = json.loads((ROOT / app / (file + ".json")).read_text())["models"]
    return {row[key]: row for row in rows}


def field(model, name):
    return next(f for f in model["fields"] if f["name"] == name)


class PublicDefaultMapping(unittest.TestCase):
    def test_boolean_storage_and_typed_user_default(self):
        source = models("openedx", "inventory")
        mapped = models("openedx")
        app = ROOT / "openedx"
        for model, name in [
            ("common/djangoapps/student/models/course_enrollment.py:CourseEnrollmentAllowed", "auto_enroll"),
            ("lms/djangoapps/certificates/models.py:CertificateAllowlist", "allowlist"),
            ("lms/djangoapps/certificates/models.py:CertificateAllowlist:history", "allowlist"),
        ]:
            key = "edx-platform:" + model
            literal = field(source[key], name)["default"]
            self.assertIs(type(literal["source_literal"]), int)
            self.assertEqual(literal["source_literal"], 0)
            self.assertIs(literal["value"], False)
            self.assertIs(mapped[key]["fields"][name]["default_policy"]["stored_literal"], False)
        text = (app / "schema-edx-platform-5.garns").read_text()
        identity = "identity[Django0Schema.OpenEdxDjangoDjangoContribAuthOwner.UserRows]"
        self.assertIn("requires value senderPk1: " + identity, text)
        self.assertEqual(" ".join(text.split()).count(
            "sender: optional[" + identity + "] default senderPk1"), 2)
        for model in ("Email", "CourseEmail"):
            key = "edx-platform:lms/djangoapps/bulk_email/models.py:" + model
            sender = field(source[key], "sender")
            self.assertTrue(sender["nullable"])
            self.assertEqual(sender["default"], 1)
            policy = mapped[key]["fields"]["sender"]["default_policy"]
            self.assertEqual(policy["host_input"], "senderPk1")
            self.assertEqual(policy["source_pk"], sender["default"])

    def test_route_absence_is_distinct_from_text_false(self):
        task = models("cape", "inventory")["CAPEv2:lib/cuckoo/core/data/task.py:Task"]
        route = field(task, "route")
        self.assertTrue(route["nullable"])
        self.assertIs(route["default"]["source_literal"], False)
        self.assertIsNone(route["default"]["value"])
        self.assertIn("route: optional Text default null\n", (ROOT / "cape/persistence.garns").read_text())

    def test_required_storage_and_separate_input(self):
        core = (ROOT / "osf/schema-core.garns").read_text()
        self.assertIn("requires value configuredWaterbutlerUrl: T.BoundedText200", core)
        self.assertIn("waterbutler_url: T.BoundedText200 default configuredWaterbutlerUrl", core)
        cedar = models("osf")["osf.io:osf/models/cedar_metadata.py:CedarMetadataTemplate"]
        for name, key in [("schema_name", "default:6"), ("cedar_id", "default:8")]:
            self.assertIn(name + ": T.BoundedText255\n", core)
            self.assertEqual(cedar["constraints"][key]["status"], "gap")
        plane = models("plane")["plane:apps/api/plane/db/models/social_connection.py:SocialLoginConnection"]
        self.assertEqual(plane["constraints"]["field.medium.default_generation"]["status"], "gap")
        self.assertIn("medium: TextAtMost20\n", (ROOT / "plane/persistence.garns").read_text())

    def test_runtime_partition_is_outside_static_module_arguments(self):
        text = (ROOT / "tenantmind/persistence.garns").read_text()
        self.assertIn("requires value canonicalDatabaseName: Text", text)
        self.assertIn("public create TenantMindPersistence as Tenant", text)
        self.assertNotIn("TenantMindPersistence[", text)
        targets = [m["target"] for m in models("tenantmind").values()
                   if m["target"].get("module") == "TenantMindPersistence"]
        self.assertTrue(targets)
        for target in targets:
            policy = target["partition"]
            self.assertEqual(policy["kind"], "host_runtime_binding")
            self.assertEqual(policy["binding"], "TenantMindRouting.canonicalDatabaseName")
