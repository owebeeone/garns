"""Exploratory record-composition probe; no include implementation or AST mutation.

Run from the member root: python -B tools/probes/record_composition.py
The known trait/graph mismatch is an observed result, not accepted composition.
"""
from copy import deepcopy
import importlib.util
import json
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))
from garns import parse_document
from garns.frontend.resolver import Resolver
from garns.resolved_graph import from_documents
from garns.backends.postgresql.probe import Column, Table, generate

FIXTURES = ROOT / 'dev-docs/examples/record-composition'
SQL_TYPES = {'Integer': 'bigint', 'Text': 'text', 'Boolean': 'boolean'}
EXPECTED = ['lower', 'upper', 'label', 'active']


def observe(name, engine):
    path = FIXTURES / name
    source = path.read_text(encoding='utf-8')
    document = parse_document(source, str(path), engine=engine)
    original = deepcopy(document)
    documents = {path: document}
    report = Resolver(documents).run()
    result = {'fixture': name, 'engine': engine,
              'complete': report['complete'], 'diagnostics': report['diagnostics']}
    if report['complete']:
        graph = from_documents(documents, path)
        world = graph.world('App')
        resources = tuple(world.resources())
        assert len(resources) == 2
        fields = [tuple(resource.fields()) for resource in resources]
        result['fields'] = [[field.name for field in group] for group in fields]
        result['distinct_instances'] = resources[0].identity != resources[1].identity
        assert result['distinct_instances']
        assert set(field.identity for field in fields[0]).isdisjoint(
            field.identity for field in fields[1])
        tables = tuple(Table(resource.identity, 'public', f'Rows_{index}',
            tuple(Column(field.identity, field.name, SQL_TYPES[field.declared_type.name], False)
                  for field in group), ('lower',))
            for index, (resource, group) in enumerate(zip(resources, fields)))
        try:
            sql = generate(world, tables)
        except ValueError as error:
            result['ddl_error'] = str(error)
        else:
            result['ddl_columns'] = sum(sql.count('"'+field+'" '+kind)
                for field, kind in [('lower','bigint'), ('upper','bigint'),
                                    ('label','text'), ('active','boolean')])
            assert result['ddl_columns'] == 8
    assert document == original, 'probe mutated authored syntax'
    result['authored_syntax_unchanged'] = True
    return result


def main():
    engines = ['python']
    if importlib.util.find_spec('_garns_native'):
        engines.append('native')
    results = []
    for engine in engines:
        traits = observe('traits.garns', engine)
        assert traits['complete'], traits
        assert traits['fields'] == [['active'], ['active']], traits
        assert traits['ddl_error'] == 'primary key references an unknown column', traits
        flat = observe('flat-control.garns', engine)
        assert flat['complete'] and flat['fields'] == [EXPECTED, EXPECTED], flat
        assert 'ddl_error' not in flat, flat
        missing = observe('missing-field.garns', engine)
        assert not missing['complete'] and missing['diagnostics'], missing
        assert all(item['code'] != 'E_INTERNAL' and item['line'] > 0
                   for item in missing['diagnostics']), missing
        results.extend([traits, flat, missing])
    # Observe current conformance behavior; these are not proposed composition rules.
    admission = []
    base = (FIXTURES / 'traits.garns').read_text(encoding='utf-8')
    variants = [
        ('repeat', base.replace('conforms Bounds', 'conforms Bounds conforms Bounds'), True),
        ('collision', base.replace('label:Text', 'lower:Text'), False),
        ('local_override', base.replace('active:Boolean', 'lower:Text active:Boolean'), True),
    ]
    for engine in engines:
        for label, source, expected in variants:
            path = FIXTURES / (label + '-in-memory.garns')
            report = Resolver({path: parse_document(source, str(path), engine=engine)}).run()
            assert report['complete'] is expected, report
            if label == 'collision':
                assert any(item['code'] == 'E_AMBIGUOUS' for item in report['diagnostics'])
            admission.append({'case': label, 'engine': engine,
                              'complete': report['complete'],
                              'codes': [item['code'] for item in report['diagnostics']]})
    if len(engines) == 2:
        left, right = results[:3], results[3:]
        assert [{k:v for k,v in item.items() if k != 'engine'} for item in left] == [
            {k:v for k,v in item.items() if k != 'engine'} for item in right]
    print(json.dumps({'status':'observations confirmed', 'results':results, 'conformance_admission':admission}, indent=2))


if __name__ == '__main__':
    main()
