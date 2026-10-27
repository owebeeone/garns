"""Coverage accounting must expose missing features, bad targets and semantic gaps."""
import json
from pathlib import Path
import tempfile
import unittest

from tools.check_public_inventory import audit, fact_present


class PublicInventoryTests(unittest.TestCase):
    def case(self, root):
        (root / "schema.garns").write_text(
            "module Example {record Entry {id:Integer label:Text} "
            "resource Entries of Entry {identity(id) supplied}}"
        )
        identity = "public:models.py:Entry"
        inventory = {
            "schema": "garns.public-inventory.v1", "application": root.name,
            "discovery": {"complete": True}, "models": [{
                "id": identity, "fields": [{"name": "id", "type": "Integer"},
                                             {"name": "label", "type": "Text"}],
                "constraints": [{"id": "pk", "kind": "primary_key", "fields": ["id"]}],
            }],
        }
        mapping = {
            "schema": "garns.public-mapping.v1", "application": root.name,
            "models": [{"source": identity,
                        "target": {"file": "schema.garns", "module": "Example",
                                   "declaration": "Entry", "resource": "Entries"},
                        "fields": {"id": {"status": "modeled", "target": "Entry.id"},
                                   "label": {"status": "modeled", "target": "label"}},
                        "constraints": {"pk": {"status": "modeled",
                                                "target": "Entries.identity"}}}],
        }
        return inventory, mapping

    def write(self, root, inventory, mapping):
        (root / "inventory.json").write_text(json.dumps(inventory))
        (root / "mapping.json").write_text(json.dumps(mapping))

    def test_complete_accounting_with_actual_declaration_targets(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            inventory, mapping = self.case(root)
            self.write(root, inventory, mapping)
            result = audit(root)
            self.assertTrue(result["passed"], result["diagnostics"])
            self.assertEqual(result["counts"]["fields"], 2)

    def test_provider_accounting_requires_actual_creation_or_explicit_gap(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            inventory, mapping = self.case(root)
            field = mapping["models"][0]["fields"]["label"]
            field["field_provider"] = {
                "status": "modeled", "file": "schema.garns",
                "module": "Example", "instance": "missing",
            }
            self.write(root, inventory, mapping)
            self.assertIn("E_FIELD_PROVIDER_TARGET", {
                item["code"] for item in audit(root)["diagnostics"]})
            with (root / "schema.garns").open("a") as output:
                output.write(" module Factory {} module Providers {create Factory as textField}")
            field["field_provider"].update(module="Providers", instance="textField")
            self.write(root, inventory, mapping)
            self.assertTrue(audit(root)["passed"])
            with (root / "schema.garns").open("a") as output:
                output.write(" module Outer {module Nested {create Factory as nestedField}}")
            field["field_provider"].update(module="Outer", instance="nestedField")
            self.write(root, inventory, mapping)
            self.assertFalse(audit(root)["passed"])
            field["field_provider"]["module"] = "WrongModule"
            self.write(root, inventory, mapping)
            self.assertFalse(audit(root)["passed"])
            field["field_provider"] = {"status": "gap", "reason": "Source provider unavailable"}
            self.write(root, inventory, mapping)
            report = audit(root)
            self.assertTrue(report["passed"], report["diagnostics"])
            self.assertEqual(report["counts"]["fields_with_gaps"], 1)
            del field["field_provider"]["reason"]
            self.write(root, inventory, mapping)
            self.assertIn("E_FIELD_PROVIDER_REASON", {
                item["code"] for item in audit(root)["diagnostics"]})

    def test_missing_source_field_and_bogus_qualified_target_are_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            inventory, mapping = self.case(root)
            del mapping["models"][0]["fields"]["label"]
            mapping["models"][0]["fields"]["id"]["target"] = "Bogus.id"
            self.write(root, inventory, mapping)
            codes = {entry["code"] for entry in audit(root)["diagnostics"]}
            self.assertIn("E_FEATURE_ACCOUNTING", codes)
            self.assertIn("E_TARGET_FIELD", codes)

    def test_key_presence_does_not_satisfy_default_or_allocation_policy(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            inventory, mapping = self.case(root)
            inventory["models"][0]["fields"][0]["generation"] = "database sequence"
            inventory["models"][0]["fields"][1]["default"] = False
            self.write(root, inventory, mapping)
            diagnostics = audit(root)["diagnostics"]
            policies = [entry for entry in diagnostics
                        if entry["code"] == "E_FIELD_POLICY_UNACCOUNTED"]
            self.assertEqual(len(policies), 2)
            self.assertTrue(fact_present(False))
            self.assertTrue(fact_present(0))
            self.assertFalse(fact_present({"kind": "none"}))

    def test_partial_field_gap_remains_visible_and_nonexistent_rule_rejects(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            inventory, mapping = self.case(root)
            mapping["models"][0]["fields"]["label"]["semantic_gap"] = "Codec unavailable"
            mapping["models"][0]["constraints"]["pk"]["target"] = "Entries.missingRule"
            self.write(root, inventory, mapping)
            result = audit(root)
            self.assertEqual(result["counts"]["fields_with_gaps"], 1)
            self.assertIn("E_CONSTRAINT_TARGET", {
                entry["code"] for entry in result["diagnostics"]})

    def test_boolean_default_is_not_a_numeric_default(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            inventory, mapping = self.case(root)
            inventory["models"][0]["fields"][0]["default"] = False
            self.write(root, inventory, mapping)
            (root / "schema.garns").write_text(
                "module Example {record Entry {id:Integer default 0 label:Text} "
                "resource Entries of Entry {identity(id) supplied}}"
            )
            self.assertIn("E_DEFAULT_VALUE", {
                entry["code"] for entry in audit(root)["diagnostics"]})

    def test_unrelated_unique_clause_is_not_coverage_for_source_uniqueness(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            inventory, mapping = self.case(root)
            inventory["models"][0]["constraints"].append({
                "id": "unique_id", "kind": "unique", "fields": ["id"]})
            mapping["models"][0]["constraints"]["unique_id"] = {
                "status": "modeled", "target": "Entries.unique"}
            self.write(root, inventory, mapping)
            (root / "schema.garns").write_text(
                "module Example {record Entry {id:Integer label:Text} "
                "resource Entries of Entry {identity(id) supplied unique(label)}}"
            )
            self.assertIn("E_CONSTRAINT_TARGET", {
                entry["code"] for entry in audit(root)["diagnostics"]})

    def test_unused_correct_domain_does_not_hide_wrong_bound_field_type(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            inventory, mapping = self.case(root)
            inventory["models"][0]["constraints"].append({
                "id": "label_length", "kind": "max_length", "fields": ["label"],
                "semantics": 100})
            mapping["models"][0]["constraints"]["label_length"] = {
                "status": "modeled", "target": "Correct.requires"}
            self.write(root, inventory, mapping)
            (root / "schema.garns").write_text(
                "module Example {"
                "intent Correct:Text requires length(value)<=100 "
                "intent Wrong:Text requires length(value)<=255 "
                "record Entry {id:Integer label:Wrong} "
                "resource Entries of Entry {identity(id) supplied}}"
            )
            codes = {entry["code"] for entry in audit(root)["diagnostics"]}
            self.assertIn("E_BOUND_LENGTH", codes)
            self.assertNotIn("E_CONSTRAINT_TARGET", codes)

    def test_database_length_cannot_be_only_an_unbound_validation_intent(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            inventory, mapping = self.case(root)
            inventory["models"][0]["constraints"].append({
                "id": "label_length", "kind": "max_length", "fields": ["label"],
                "semantics": 100, "database_enforced": True})
            mapping["models"][0]["constraints"]["label_length"] = {
                "status": "modeled", "target": "Correct.requires"}
            self.write(root, inventory, mapping)
            (root / "schema.garns").write_text(
                "module Example {intent Correct:Text requires length(value)<=100 "
                "record Entry {id:Integer label:Text} "
                "resource Entries of Entry {identity(id) supplied}}"
            )
            self.assertIn("E_BOUND_LENGTH", {
                entry["code"] for entry in audit(root)["diagnostics"]})

    def test_resource_selection_requires_actual_world_instance_identity(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            inventory, mapping = self.case(root)
            (root / "schema.garns").write_text(
                'module Example {public record Entry {id:Integer label:Text} public resource Entries of Entry {identity(id) supplied}} module Derived inherits Example as persistence {} create Derived as Stray world PublicWorld {public create Derived as Data} export create PublicWorld as Live'
            )
            target = mapping["models"][0]["target"]
            target["selected"] = {"path": "Stray.Entries"}
            self.write(root, inventory, mapping)
            codes = {entry["code"] for entry in audit(root, True)["diagnostics"]}
            self.assertIn("E_WORLD_REACHABILITY", codes)
            target["selected"]["path"] = "Live.Data.Entries"
            self.write(root, inventory, mapping)
            result = audit(root, True)
            self.assertTrue(result["passed"], result["diagnostics"])
            self.assertEqual(result["selections"]["resources"][0]["worlds"], ["Live"])

    def test_many_to_many_navigation_is_not_an_extra_stored_owner_field(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            inventory, mapping = self.case(root)
            inventory["models"][0]["fields"][1]["type"] = "ManyToManyField"
            self.write(root, inventory, mapping)
            codes = {entry["code"] for entry in audit(root)["diagnostics"]}
            self.assertIn("E_M2M_STORED_NAVIGATION", codes)

    def test_read_only_query_projection_requires_existing_query_parameter(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            inventory, mapping = self.case(root)
            with (root / "schema.garns").open("a") as stream:
                stream.write(" module Navigation {query Related(owner:Integer) {"
                             "from input as row show row}}")
            mapping["models"][0]["fields"]["label"]["target"] = {
                "module": "Navigation", "declaration": "Related",
                "clause": "query_result", "parameter": "owner"}
            self.write(root, inventory, mapping)
            result = audit(root)
            self.assertTrue(result["passed"], result["diagnostics"])
            mapping["models"][0]["fields"]["label"]["target"]["parameter"] = "missing"
            self.write(root, inventory, mapping)
            self.assertIn("E_TARGET_FIELD", {
                entry["code"] for entry in audit(root)["diagnostics"]})

    def test_constructor_contract_requires_actual_signature_method(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            inventory, mapping = self.case(root)
            with (root / "schema.garns").open("a") as stream:
                stream.write(' module Construction {signature Factory {function newEntry() : Integer}}')
            inventory["models"][0]["constraints"].append({
                "id": "constructor", "kind": "constructor", "fields": []})
            contract = {"module": "Construction", "declaration": "Factory",
                        "clause": "method", "member": "newEntry"}
            mapping["models"][0]["constraints"]["constructor"] = {
                "status": "modeled", "target": contract}
            self.write(root, inventory, mapping)
            self.assertTrue(audit(root)["passed"])
            contract["member"] = "missing"
            self.write(root, inventory, mapping)
            self.assertIn("E_CONSTRAINT_TARGET", {
                entry["code"] for entry in audit(root)["diagnostics"]})

    def test_open_document_contract_requires_actual_format_policy(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            inventory, mapping = self.case(root)
            inventory["models"][0]["constraints"].append({
                "id": "open_keys", "kind": "unknown_keys", "fields": []})
            mapping["models"][0]["constraints"]["open_keys"] = {
                "status": "modeled", "target": {"declaration": "Wire",
                                                  "clause": "preserve_unknown"}}
            self.write(root, inventory, mapping)
            for policy, passed in [("preserve_unknown", True), ("unique_text_keys", False)]:
                (root / "schema.garns").write_text(
                    "module Example {record Entry {id:Integer label:Text} "
                    "resource Entries of Entry {identity(id) supplied} "
                    f"format Wire:Entry {{{policy}}}}}"
                )
                result = audit(root)
                self.assertEqual(result["passed"], passed, result["diagnostics"])

    def test_foreign_reference_requires_selected_canonical_target_family(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            inventory, mapping = self.case(root)
            identity = "public:models.py:Link"
            inventory["models"].append({"id": identity, "fields": [
                {"name": "id", "type": "Integer"},
                {"name": "owner", "type": "ForeignKey"}], "constraints": []})
            mapping["models"][0]["target"]["selected"] = {"path": "Canonical.Entries"}
            mapping["models"].append({"source": identity, "target": {
                "file": "schema.garns", "module": "Links", "declaration": "Link",
                "resource": "Links", "selected": {"path": "Live.Data.Child.Links"}},
                "fields": {key: {"status": "modeled", "target": key}
                           for key in ["id", "owner"]}, "constraints": {}})
            self.write(root, inventory, mapping)
            for owner, passed in [("Stray", False), ("Canonical", True)]:
                (root / "schema.garns").write_text(
                    "module Example {public record Entry {id:Integer label:Text} "
                    "public resource Entries of Entry {identity(id) supplied}} "
                    "create Example as Canonical create Example as Stray "
                    f"module Links {{public type OwnerId=identity<{owner}.Entries> "
                    "public record Link {id:Integer owner:OwnerId} "
                    "public resource Links of Link {identity(id) supplied}} "
                    "module Bundle {public shared inherit Canonical as Owners "
                    "public create Links as Child} "
                    "world W {public create Bundle as Data} export create W as Live"
                )
                result = audit(root, True)
                self.assertEqual(result["passed"], passed, result["diagnostics"])
                if not passed:
                    self.assertIn("E_REFERENCE_FAMILY", {
                        entry["code"] for entry in result["diagnostics"]}, result["diagnostics"])

    def test_array_element_null_and_width_are_independent_of_container_policy(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            inventory, mapping = self.case(root)
            inventory["models"][0]["fields"][1].update({
                "type": "ArrayField", "array_element_domain": {
                    "logical_type": "Text", "storage_nullable": True, "max_length": 100}})
            self.write(root, inventory, mapping)
            cases = [("list<Bounded>", "E_ARRAY_ELEMENT_NULL"),
                     ("list<optional<Wrong>>", "E_ARRAY_ELEMENT_BOUND"),
                     ("Items", None)]
            for carrier, rejected in cases:
                (root / "schema.garns").write_text(
                    "module Example {intent Bounded:Text requires length(value)<=100 "
                    "intent Wrong:Text requires length(value)<=255 "
                    "type Items=list<optional<Bounded>> requires length(value)<=3 "
                    f"record Entry {{id:Integer label:optional<{carrier}>}} "
                    "resource Entries of Entry {identity(id) supplied}}")
                result = audit(root)
                if rejected:
                    self.assertIn(rejected, {item["code"] for item in result["diagnostics"]})
                else:
                    self.assertTrue(result["passed"], result["diagnostics"])

    def test_array_storage_integer_width_does_not_become_input_positivity(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            inventory, mapping = self.case(root)
            inventory["models"][0]["fields"][1].update({
                "type": "ArrayField", "array_element_domain": {
                    "logical_type": "Integer", "storage_nullable": True,
                    "minimum": -32768, "maximum": 32767}})
            self.write(root, inventory, mapping)
            for carrier, passed in [("Integer", False), ("Positive", False), ("Signed", True)]:
                (root / "schema.garns").write_text(
                    "module Example {intent Signed:Integer "
                    "requires value>=-32768 and value<=32767 "
                    "intent Positive:Integer requires value>=0 and value<=32767 "
                    f"record Entry {{id:Integer label:list<optional<{carrier}>>}} "
                    "resource Entries of Entry {identity(id) supplied}}")
                result = audit(root)
                self.assertEqual(result["passed"], passed, result["diagnostics"])


if __name__ == "__main__":
    unittest.main()
