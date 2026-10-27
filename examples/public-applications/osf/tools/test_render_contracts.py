"""Focused source/renderer regressions. Run with Python 3.13; no upstream imports."""
import ast
import json
import re
import unittest
from unittest.mock import patch

import render_schema as renderer
from validation_rules import expression, local_choices, scalar, source_tree


class RenderContractsTests(unittest.TestCase):
    def test_source_constant_factory_is_inlined(self):
        tree = source_tree('osf.io', 'osf/models/notification_type.py')
        function = next(node for node in tree.body if isinstance(node, ast.FunctionDef)
                        and node.name == 'get_default_frequency_choices')
        returned = next(node.value for node in ast.walk(function) if isinstance(node, ast.Return))
        self.assertIsInstance(returned, ast.Call)
        self.assertEqual(returned.func.attr, 'copy')
        binding = next(node.value for node in function.body if isinstance(node, ast.Assign)
                       and any(isinstance(target, ast.Name) and target.id == returned.func.value.id
                               for target in node.targets))
        expected = ast.literal_eval(binding)
        actual = renderer.host_default('Test', {'kind': 'symbol', 'name': function.name}, 'list<Text>')
        self.assertEqual(json.loads(actual), expected)
        self.assertNotIn('get_default_frequency_choices', renderer.HOST_DEFAULTS['Test'])

    def test_negative_default_and_arithmetic_bound(self):
        negative = {'kind': 'unary', 'operator': 'USub',
                    'value': {'kind': 'literal', 'value': 1}}
        self.assertEqual(renderer.literal_default(negative), '-1')
        self.assertEqual(scalar({'kind': 'binary', 'operator': 'Mult',
                                 'left': {'kind': 'literal', 'value': 60},
                                 'right': {'kind': 'literal', 'value': 4}}), 240)

    def test_unknown_default_does_not_create_placeholder(self):
        with self.assertRaisesRegex(ValueError, 'Unreviewed OSF default'):
            renderer.host_default('Test', {'kind': 'symbol', 'name': 'unknown_default'}, 'Text')

    def test_creation_and_modification_keep_distinct_events(self):
        model = next(item for item in renderer.MODELS.values()
                     if item['path'] == 'addons/bitbucket/models.py' and item['name'] == 'NodeSettings')
        rendered = '\n'.join(renderer.render_model(model))
        self.assertIn('created: T.Timestamp assigned now on create\n', rendered)
        self.assertIn('modified: T.Timestamp assigned now on create, update\n', rendered)
        self.assertNotIn('default_', rendered)

    def test_source_minimum_becomes_expression(self):
        model = next(item for item in renderer.MODELS.values() if item['name'] == 'IntervalSchedule')
        constraint = next(item for item in model['constraints'] if item['kind'] == 'validation')
        result, reason = expression(constraint, renderer.DATA['enums'])
        self.assertIsNone(reason)
        self.assertEqual(result, 'value >= 1')

    def test_partial_choice_tuple_is_not_silently_accepted(self):
        constraint = {'semantics': {'kind': 'symbol', 'name': 'CHOICES'},
                      'evidence': [{'repository': 'unused', 'path': 'unused', 'line': 1}]}
        with patch('validation_rules.source_tree', return_value=ast.parse(
                'CHOICES = [(1, "one"), dynamic_entry]')):
            self.assertIsNone(local_choices(constraint))

    def test_wrapping_preserves_quoted_default(self):
        source = '        field: Text default ' + json.dumps('one two three four five six ' * 2)
        source += ' assigned now on create, update'
        quoted = r'"(?:\\.|[^"\\])*"'
        self.assertEqual(re.findall(quoted, renderer.wrap([source])), re.findall(quoted, source))
        self.assertTrue(all(len(line) <= 100 for line in renderer.wrap([source]).splitlines()))

    def test_document_dependencies_use_whole_document(self):
        mapping = json.loads((renderer.HERE / 'mapping.json').read_text())
        by_id = {entry['source']: entry for entry in mapping['models']}
        for model in renderer.MODELS.values():
            for constraint in model['constraints']:
                if constraint['kind'] == 'json-schema-dependencies':
                    contract = by_id[model['id']]['constraints'][constraint['id']]['host_contract']
                    self.assertEqual(mapping['host_validators']['Structures'][contract]['type'],
                                     'T.JsonValue')

    def test_source_choice_type_mismatch_is_reported(self):
        model = next(item for item in renderer.MODELS.values()
                     if item['name'] == 'CollectionSubmissionAction')
        constraint = next(item for item in model['constraints'] if item['kind'] == 'domain')
        result = renderer.validation_contract('Test', model, constraint, 'Integer', [])
        self.assertEqual(result['status'], 'gap')
        self.assertIn('textual choice', result['reason'])

    def test_generated_composition_and_relation_names_are_readable(self):
        application = (renderer.HERE / 'application.garns').read_text()
        self.assertIn('world OsfPersistence {', application)
        self.assertIn('public create CorePackage.OsfCore as core', application)
        self.assertIn('export create OsfPersistence as OsfApplication', application)
        for path in renderer.HERE.glob('schema-*.garns'):
            text = path.read_text()
            self.assertNotRegex(text, r"\b(?:abstract|generic|resolve)_[0-9a-f]{10}\b", path.name)
            self.assertNotRegex(text, r"\bdecode[0-9]+\b", path.name)
            self.assertNotRegex(text, r"\bmethod\s+\w+", path.name)

    def test_no_hashed_default_or_validation_callback_remains(self):
        for path in renderer.HERE.glob('schema-*.garns'):
            text = path.read_text()
            self.assertNotRegex(text, r'\b(?:default|validate)_[0-9a-f]{12}\b', path.name)
            self.assertNotIn('DefaultsHost', text, path.name)
            self.assertNotIn('ValidationHost', text, path.name)


if __name__ == '__main__':
    unittest.main()
