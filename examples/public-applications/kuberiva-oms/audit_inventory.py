"""Read-only closure audit for the pinned public OMS schema and authored mapping.

Run from any directory with a fresh public checkout argument. This does not import
or execute the application, inspect environment values, or install dependencies.
Compiler admission is a separate supported `python -m garns check` invocation.
"""
from __future__ import annotations

import ast
import collections
import json
import re
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
PIN = '953f243f3e7a096262710481fa82fd12f1e47936'


def fail(condition, detail):
    if not condition:
        raise AssertionError(detail)


def name(node):
    if isinstance(node, ast.Name):
        return node.id
    if isinstance(node, ast.Attribute):
        return name(node.value) + '.' + node.attr
    return type(node).__name__


def assignments(cls):
    for node in cls.body:
        if isinstance(node, ast.Assign) and isinstance(node.targets[0], ast.Name):
            yield node.targets[0].id, node


def body_for(source, declaration):
    # Ignore comments/string contents before matching structural declaration braces.
    scrubbed = re.sub(r'"(?:\\.|[^"\\])*"|//[^\n]*', '""', source)
    declaration_re = r'\b(?:record|value|enum|signature)\s+' + re.escape(declaration) + r'\s*\{'
    found = re.search(declaration_re, scrubbed)
    if found is None:
        return scrubbed
    start = found.end()
    depth = 1
    for offset in range(start, len(scrubbed)):
        if scrubbed[offset] == '{':
            depth += 1
        elif scrubbed[offset] == '}':
            depth -= 1
            if depth == 0:
                return scrubbed[start:offset]
    raise AssertionError('Unclosed declaration ' + declaration)


def audit(root):
    revision = subprocess.check_output(
        ['git', '-C', str(root), 'rev-parse', 'HEAD'], text=True
    ).strip()
    fail(revision == PIN, 'Public source revision changed')
    inventory = json.loads((HERE / 'inventory.json').read_text())
    mapping = json.loads((HERE / 'mapping.json').read_text())
    fail(inventory['schema'] == 'garns.public-inventory.v1', 'Wrong inventory schema')
    fail(mapping['schema'] == 'garns.public-mapping.v1', 'Wrong mapping schema')
    models = {item['id']: item for item in inventory['models']}
    mapped = {item['source']: item for item in mapping['models']}
    fail(len(models) == len(inventory['models']), 'Duplicate source model identity')
    fail(len(mapped) == len(mapping['models']), 'Duplicate model mapping')
    fail(set(models) == set(mapped), 'Model mapping identity sets differ')
    column_count = relation_count = property_count = table_count = 0
    database_actions = collections.Counter()
    orm_delete_count = 0
    source_tables = set()
    source_enum_ids = set()
    trees = {}
    for path in sorted((root / 'app').rglob('*.py')):
        relative = str(path.relative_to(root))
        tree = ast.parse(path.read_text())
        trees[relative] = tree
        if not relative.startswith('app/models/postgres/'):
            continue
        for cls in tree.body:
            if not isinstance(cls, ast.ClassDef):
                continue
            assigned = dict(assignments(cls))
            identity = 'oms:' + relative + ':' + cls.name
            if '__tablename__' not in assigned:
                members = {key for key, node in assigned.items()
                           if isinstance(node.value, ast.Constant)}
                if members:
                    source_enum_ids.add(identity)
                    fail(identity in models, 'Missing value domain ' + identity)
                    actual = {field['name'] for field in models[identity]['fields']}
                    fail(actual == members, 'Value domain fields differ: ' + identity)
                continue
            table_count += 1
            table = assigned['__tablename__'].value.value
            source_tables.add(table)
            fail(identity in models, 'Missing ORM table: ' + identity)
            fail(models[identity]['bases'] == [name(base) for base in cls.bases], identity)
            expected = set()
            for field_name, node in assigned.items():
                if not isinstance(node.value, ast.Call):
                    continue
                call = name(node.value.func)
                if call == 'Column':
                    column_count += 1
                    for fk in ast.walk(node.value):
                        if not isinstance(fk, ast.Call) or name(fk.func) != 'ForeignKey':
                            continue
                        options = {key.arg: ast.literal_eval(key.value) for key in fk.keywords}
                        action = options.get('ondelete')
                        database_actions[action or 'NO ACTION'] += 1
                        facts = next(field for field in models[identity]['fields']
                                     if field['name'] == field_name)
                        fail(facts['relationship'].get('ondelete') == action,
                             identity + ':' + field_name + ' source FK action differs')
                        target = mapped[identity]['target']
                        authored = (HERE / target['file']).read_text()
                        body = body_for(authored, cls.name)
                        line = re.search(r'\b' + re.escape(field_name) +
                                         r'\s*:[^\n]*(?:\n {12,}[^\n]*)*', body)
                        expected_policy = {'CASCADE': 'cascade', 'SET NULL': 'detach',
                                    None: 'restrict'}[action]
                        fail(line and 'deletion ' + expected_policy in line.group(),
                             identity + ':' + field_name + ' authored FK action differs')
                elif call == 'relationship':
                    relation_count += 1
                    options = {key.arg: ast.literal_eval(key.value)
                               for key in node.value.keywords
                               if isinstance(key.value, ast.Constant)}
                    if 'all' in options.get('cascade', ''):
                        orm_delete_count += 1
                        facts = next(field for field in models[identity]['fields']
                                     if field['name'] == field_name)
                        contract = facts.get('parent_delete_contract', {})
                        fail(contract.get('enforcement_locus') == 'ORM cascade, not database FK',
                             identity + ':' + field_name + ' missing separate ORM delete contract')
                else:
                    continue
                expected.add(field_name)
            for prop in cls.body:
                if isinstance(prop, ast.FunctionDef) and any(
                    name(decorator) == 'property' for decorator in prop.decorator_list
                ):
                    expected.add(prop.name)
                    property_count += 1
            actual = {field['name'] for field in models[identity]['fields']}
            fail(actual == expected, 'ORM member closure differs: ' + identity)
    fail(table_count == 46, 'Expected all 46 table declarations at the pinned revision')
    fail(column_count == 636, 'Expected all 636 explicit columns')
    fail(relation_count == 77, 'Expected all 77 relationship descriptors')
    fail(property_count == 5, 'Expected all five computed ORM properties')
    mongo_methods = {
        'create_index', 'insert_one', 'insert_many', 'replace_one', 'update_one',
        'update_many', 'find', 'find_one', 'aggregate',
    }
    observed_collections = set()
    for path, tree in trees.items():
        if path.endswith(('e2e_testing.py', 'api_integration_testing.py')):
            continue
        for node in ast.walk(tree):
            if isinstance(node, ast.Call) and isinstance(node.func, ast.Attribute):
                receiver = node.func.value
                if node.func.attr in mongo_methods and isinstance(receiver, ast.Attribute):
                    observed_collections.add(receiver.attr)
            if isinstance(node, ast.Constant) and isinstance(node.value, str):
                for table in re.findall(r'CREATE TABLE IF NOT EXISTS (\w+)', node.value):
                    fail(table in source_tables, 'Uninventoried DDL table: ' + table)
    inventoried_collections = {
        model['collection'] for model in models.values()
        if model['kind'] == 'document_collection'
    }
    fail(observed_collections == inventoried_collections, 'Mongo collection closure differs')
    field_total = constraint_total = field_gaps = constraint_gaps = 0
    for identity, model in models.items():
        binding = mapped[identity]
        fields = {field['name'] for field in model['fields']}
        constraints = {constraint['id'] for constraint in model['constraints']}
        fail(len(fields) == len(model['fields']), 'Duplicate field: ' + identity)
        fail(len(constraints) == len(model['constraints']), 'Duplicate constraint: ' + identity)
        fail(set(binding['fields']) == fields, 'Field mapping keys differ: ' + identity)
        fail(set(binding['constraints']) == constraints,
             'Constraint mapping keys differ: ' + identity)
        field_total += len(fields)
        constraint_total += len(constraints)
        target = binding.get('target')
        if target:
            source = (HERE / target['file']).read_text()
            declaration = target['declaration']
            fail(re.search(r'\b' + re.escape(declaration) + r'\b', source), declaration)
            record_body = body_for(source, declaration)
            for key, item in binding['fields'].items():
                if item['status'] != 'modeled':
                    continue
                expression = item['target']
                if isinstance(expression, dict) and expression.get('clause') == 'query_result':
                    symbol = expression['declaration']
                    fail(re.search(r'\bquery\s+' + re.escape(symbol) + r'\b', source), symbol)
                else:
                    fail(re.search(r'\b' + re.escape(key) + r'\b', record_body),
                         identity + ':' + key)
        else:
            fail(binding.get('reason'), 'Missing explicit non-row explanation: ' + identity)
        for group in ['fields', 'constraints']:
            for item in binding[group].values():
                fail(item['status'] in ['modeled', 'gap'], 'Unknown mapping status')
                if item['status'] == 'gap':
                    fail(all(item.get(key) for key in ['reason', 'source_evidence', 'limitation']),
                         'Gap lacks exact evidence or limitation')
                    field_gaps += group == 'fields'
                    constraint_gaps += group == 'constraints'
    for path in HERE.glob('*.garns'):
        for index, line in enumerate(path.read_text().splitlines(), 1):
            fail(len(line) <= 100, str(path) + ':' + str(index) + ' exceeds 100 columns')
            fail(line == line.rstrip(), str(path) + ':' + str(index) + ' has trailing whitespace')
    return {
        'revision': revision, 'source_profile_closed': True,
        'models': len(models), 'orm_tables': table_count, 'orm_columns': column_count,
        'orm_relationships': relation_count, 'orm_properties': property_count,
        'database_fk_actions': dict(database_actions),
        'orm_parent_delete_contracts': orm_delete_count,
        'source_value_domains': len(source_enum_ids),
        'mongo_collections': len(observed_collections), 'fields': field_total,
        'constraints': constraint_total, 'field_gaps': field_gaps,
        'constraint_gaps': constraint_gaps,
        'partial_native_gaps': sum(
            'physical_realization' in item
            for binding in mapped.values() for item in binding['constraints'].values()
        ),
        'contracts': len(inventory['contracts']),
        'model_kinds': dict(collections.Counter(model['kind'] for model in models.values())),
    }


if __name__ == '__main__':
    if len(sys.argv) != 2:
        raise SystemExit('usage: audit_inventory.py /path/to/fresh/public/OMS')
    print(json.dumps(audit(Path(sys.argv[1]).resolve()), indent=2))
