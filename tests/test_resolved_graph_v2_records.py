"""Single current graph profile and generated JSON/CBOR records; no resolver."""
from copy import deepcopy
import json
import unittest

from garns.resolved_graph import records
from garns.resolved_graph.generated import api


def ref(name="empty"):
    return {"ref": name}


def profile():
    return {
        "format": "garns.resolved-graph", "version": 2, "state": "complete",
        "sources": [], "roots": [], "diagnostics": [], "generic_dependencies": [],
        "nodes": {
            "empty": {"tag": "sequence", "length": "0", "representation": {"kind": "items", "items": []}},
            "decl": {"tag": "declaration", "view": "world", "kind": "world", "name": "App", "path": ["App"],
                     "origin": None, "bindings": ref(), "arguments": ref(), "template_requirements": ref(),
                     "target_scopes": ref(), "alias_target": None, "constant_value": None,
                     "owner": None, "component_view": ref("view"), "referent": None,
                     "role_owner": None, "semantic_reference": None,
                     "details": {"declarations": ref(), "primary_view": ref("view"), "lookups": ref()}},
            "view": {"tag": "component_view", "role": "definition", "component": None,
                     "facade": ref("decl"), "definition": ref("decl"), "bindings": ref(),
                     "members": ref(), "edges": ref(), "lexical_scopes": [], "projection_of": None,
                     "projection_members": [], "member_lookup_status": "complete"},
        },
    }


class ComponentRecordBindingsTests(unittest.TestCase):
    def test_generated_schema_identity_is_current(self):
        self.assertEqual(api.GraphDocument.DESCRIPTOR.qualified_name,
                         "garns.resolved_graph.v2.GraphDocument")

    def roundtrip(self, value):
        document = records.loads_records(json.dumps(value))
        self.assertEqual(json.loads(records.dumps_records(document)), value)
        from taut.wire import codec
        encoded = codec.encode(api.SCHEMA, "GraphDocument", records._native(document))
        decoded = records._typed(api.GraphDocument, codec.decode(api.SCHEMA, "GraphDocument", encoded))
        self.assertEqual(records._native(decoded), records._native(document))
        return document

    def test_current_graph_json_and_generated_cbor_roundtrip(self):
        self.roundtrip(profile())

    def test_only_current_version_is_accepted_before_envelope_shape(self):
        for version in (-1, 0, 1, 3, "2", 2.0, True, None):
            with self.subTest(version=version), self.assertRaisesRegex(ValueError, "[Uu]nsupported graph version"):
                records.loads_records(json.dumps({"version": version}))
        document = records.loads_records(json.dumps(profile()))
        document.version = 1
        with self.assertRaisesRegex(ValueError, "[Uu]nsupported graph version"):
            records.dumps_records(document)

    def test_nullable_routines_are_data_but_missing_fields_are_not_injected(self):
        value = profile()
        declaration = value["nodes"]["decl"]
        declaration.update(view="field", kind="field", details={"declared_type": ref("decl"),
                           "default_expressions": None, "policy_expressions": None})
        self.roundtrip(value)
        for key in ("default_expressions", "policy_expressions"):
            malformed = deepcopy(value)
            del malformed["nodes"]["decl"]["details"][key]
            with self.assertRaises(ValueError):
                records.loads_records(json.dumps(malformed))

    def test_reviewed_relation_references_surface_status_and_absent_records(self):
        value = profile()
        declaration = value["nodes"]["decl"]
        declaration.update(view="relation", kind="source", referent=ref("decl"), role_owner=ref("decl"),
                           semantic_reference=ref("decl"), details={"declared_row": ref("decl"),
                           "key_paths": [["id"]], "query": None, "forwarded_fields": ref()})
        value["nodes"]["view"].update(role="surface_projection", projection_of=ref("view"),
                                    projection_members=[{"name": "private", "public_sources": []}],
                                    member_lookup_status="pending")
        value["nodes"]["lookup"] = {"tag": "lookup", "root_world": ref("decl"), "context_view": ref("view"),
                                     "mode": "member", "path": ["private"], "outcome": "absent", "selected_source": None,
                                     "target": None, "continuation_view": None, "candidates": ref(), "unavailable_reason": None}
        document = self.roundtrip(value)
        self.assertIsNotNone(document.nodes["decl"].declaration.relation)
        for paths in ([], [[]], [["id"], ["id"]], [[""]]):
            malformed = deepcopy(value)
            malformed["nodes"]["decl"]["details"]["key_paths"] = paths
            with self.assertRaises(ValueError):
                records.loads_records(json.dumps(malformed))

    def test_current_nullable_and_projection_fields_are_required_keys(self):
        for node, key in (("decl", "referent"), ("decl", "role_owner"), ("decl", "semantic_reference"),
                          ("view", "projection_of"), ("view", "projection_members"), ("view", "member_lookup_status")):
            malformed = profile()
            del malformed["nodes"][node][key]
            with self.subTest(key=key), self.assertRaises(ValueError):
                records.loads_records(json.dumps(malformed))

    def test_runtime_literal_arms_validate_and_use_current_generated_cbor(self):
        from taut.wire import codec
        decimal = api.ValueRecord(api.ValueKind.decimal_literal,
                                  decimal_literal=api.DecimalLiteralDetails(api.DecimalSign.positive, "150", "-2"))
        null = api.ValueRecord(api.ValueKind.null_literal, null_literal=api.NullLiteralDetails())
        for value in (decimal, null):
            self.assertTrue(value.is_valid())
            native = records._native(value)
            encoded = codec.encode(api.SCHEMA, "ValueRecord", native)
            decoded = records._typed(api.ValueRecord, codec.decode(api.SCHEMA, "ValueRecord", encoded))
            self.assertEqual(records._native(decoded), native)
        decimal.null_literal = api.NullLiteralDetails()
        self.assertFalse(decimal.is_valid())

    def test_existing_pending_requirement_and_compact_sequence_records_roundtrip(self):
        value = profile()
        value["state"] = "pending"
        value["nodes"].update({
            "slice": {"tag": "sequence", "length": "0", "representation": {"kind": "slice", "source": ref(), "start": "0"}},
            "concat": {"tag": "sequence", "length": "0", "representation": {"kind": "concat", "parts": [ref(), ref("slice")]}},
            "requirement": {"tag": "requirement", "role": "family", "expression": ref("expr"), "origin": None},
            "symbolic": {"tag": "symbolic_input", "formal": ref("decl"), "role": "value", "constraint": None, "origin": None},
            "evaluation": {"tag": "pending", "operation": "value", "symbolic_inputs": ref(), "origin": None,
                           "details": {"syntax": ref("syntax"), "bindings": ref()}},
            "application": {"tag": "pending", "operation": "application", "symbolic_inputs": ref(), "origin": None,
                            "details": {"family": ref("decl"), "segments": [{"kind": "known", "items": ref()},
                                        {"kind": "expansion", "expansion": ref("evaluation")}] }},
            "cause": {"tag": "cause", "kind": "pending", "label": "synthetic", "origin": None, "causes": ref()},
            "dependency": {"tag": "generic_dependency", "pending": ref("application"), "symbolic_inputs": ref(),
                           "dependents": ref(), "origin": None, "causes": ref()},
        })
        value["generic_dependencies"] = [ref("dependency")]
        self.roundtrip(value)

    def test_list_element_type_depth_is_compact_canonical_data(self):
        for depth in ("0", "3", "9" * 1000):
            value = profile()
            value["nodes"]["list"] = {"tag": "value", "kind": "list",
                                     "element_type": {"scalar_kind": "integer", "list_depth": depth}, "items": ref()}
            document = self.roundtrip(value)
            self.assertEqual(document.nodes["list"].value.list_value.element_type.list_depth, depth)
        for depth in ("", "00", "01", "-1", "+1", "1e3", "١", 0):
            value = profile()
            value["nodes"]["list"] = {"tag": "value", "kind": "list",
                                     "element_type": {"scalar_kind": "integer", "list_depth": depth}, "items": ref()}
            with self.subTest(depth=depth), self.assertRaises(ValueError):
                records.loads_records(json.dumps(value))


if __name__ == "__main__":
    unittest.main()
