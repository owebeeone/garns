"""Development-only checks that graph-rule annotations cannot drift silently."""

from copy import deepcopy
from dataclasses import replace
import unittest

from resolved_graph_rules import compile_rules, load


class RuleCompilationTests(unittest.TestCase):
    def setUp(self):
        self.schema, self.rules = load()
        self.rules = deepcopy(self.rules)

    def test_same_schema_and_rules_emit_identical_rust(self):
        first = compile_rules(self.schema, self.rules)
        self.assertEqual(first, compile_rules(self.schema, deepcopy(self.rules)))
        self.assertIn("required declared_type", first)
        self.assertIn("optional alias_target", first)
        self.assertIn("generic_dependency => GenericDependency", first)

    def test_field_local_properties_compile_identically_after_probe_json_round_trip(self):
        schema, rules = load(field_local_probe=True)
        self.assertEqual(rules, self.rules)
        self.assertEqual(compile_rules(schema, rules), compile_rules(self.schema, self.rules))

    def test_renamed_or_nonreference_field_cannot_generate_a_silent_noop(self):
        for field in ("declared_typo", "name"):
            with self.subTest(field=field):
                rules = deepcopy(self.rules)
                rule = rules["references"]["check_field_type"]
                rule["record"] = "DeclarationRecord" if field == "name" else "FieldDetails"
                rule["fields"] = {field: {}}
                with self.assertRaises(ValueError):
                    compile_rules(self.schema, rules)

    def test_unknown_or_ambiguous_target_predicates_are_rejected(self):
        for predicate in ({"tag": "typo"}, {"view": "type_view"},
                          {"tag": "declaration", "view": "typo"}, {"permission": "allow"}):
            with self.subTest(predicate=predicate):
                rules = deepcopy(self.rules)
                rules["references"]["check_field_type"]["fields"]["declared_type"] = predicate
                with self.assertRaises(ValueError):
                    compile_rules(self.schema, rules)

    def test_new_payload_without_matching_discriminator_stops_generation(self):
        record = self.schema.messages["NodeRecord"]
        extra = replace(record.fields[1], name="unregistered_payload", tag=99)
        messages = dict(self.schema.messages)
        messages[record.name] = replace(record, fields=(*record.fields, extra))
        schema = replace(self.schema, messages=messages)
        with self.assertRaises(ValueError):
            compile_rules(schema, self.rules)


if __name__ == "__main__":
    unittest.main()
