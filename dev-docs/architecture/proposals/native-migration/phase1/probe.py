"""Run in the member root with PYTHONPATH including the root and native build."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path('tests').resolve()))
CASES = """
native_application_graph native_library_entry resolved_graph_native resolved_graph_records
native_parser renamer_cli validation_cli.ValidationIntegrationTests.test_imported_template_and_inherited_substitution
references target_naming postgresql_probe value_evaluator backends
""".split()


def cli(*args):
    result = subprocess.run([sys.executable, '-m', 'garns', *args, '--diagnostic-format=jsonl'],
                            text=True, capture_output=True)
    return result.returncode, [json.loads(x) for x in result.stderr.splitlines()], result.stdout


def historical(folder):
    import garns
    from garns.frontend import load
    from garns.resolved_graph import resolve_garns, from_documents
    custom = garns.make_parser('start: "alone"')
    assert str(garns.parse_text('alone', custom).data) == 'start'
    with patch('garns.parser.make_parser', wraps=garns.make_parser) as parser:
        source = 'module Example {}'
        doc = garns.parse_document(source, engine='python')
        assert parser.called
        parser.reset_mock()
        assert doc == garns.parse_document(source)
        assert parser.called
    assert doc == garns.parse_document(source, engine='native')
    path = folder / 'bad.garns'
    path.write_text('module Bad { public type Item=Missing public type Other=Absent }')
    for prefix in [[], ['parse']]:
        code, errors, raw = cli(*prefix, path, '--dump-tree')
        assert code == 0 and not errors and json.loads(raw)['root']
    code, errors, raw = cli('check', path, '--json')
    assert code == 1 and not json.loads(raw)['passed']
    def point(d):
        loc = d['location']
        assert Path(loc['file']) == path
        return loc['line'], loc['column']
    assert [(d['code'], point(d), [point(n) for n in d['related']]) for d in errors] == [
        ('E_NAME', (1, 31), [(1, 1), (1, 21)]),
        ('E_NAME', (1, 57), [(1, 1), (1, 46)])]
    path.write_text('module Generic[module Dependency] {public type Item=Dependency.Future}')
    for options, status in [([], 0), (['--require-complete'], 3)]:
        code, errors, raw = cli('check', path, '--json', *options)
        report = json.loads(raw)
        assert code == status and report['passed'] and not report['complete']
        assert [d['code'] for d in errors] == (['E_INCOMPLETE'] if status else [])
        assert any(o['member'] == 'Future' for o in report['dependent_obligations'])
    assert cli('check', folder / 'missing.garns')[0] == 2
    entry = Path('tests/analysis_fixtures/main.garns').resolve()
    docs, errors = load([entry])
    assert not errors
    for graph in [from_documents(docs, entry), resolve_garns(entry)]:
        a, b = graph.worlds()
        assert a.identity != b.identity
        for w, target in zip((a, b), ('mainBuild', 'mainDeployment')):
            assert w.path == (target, 'application', 'Application')
            rows, = w.resources()
            field, = rows.fields()
            assert (rows.name, rows.identity_paths, field.name) == ('Rows', (('id',),), 'id')
            assert field.declared_type.name == 'Text'
            assert rows.identity == next(iter(w.resources())).identity
    print('historical assertions passed')


def main():
    if sys.flags.optimize or os.environ.get('GARNS_PARSER_ENGINE') != 'python':
        raise SystemExit('Require assertions and historical python engine')
    seen = set()
    def trace(frame, event, arg):
        if event == 'call':
            name = frame.f_globals.get('__name__', '')
            if name.startswith('garns.') and frame.f_code.co_name != '<module>':
                seen.add((name, frame.f_code.co_qualname))
    sys.setprofile(trace)
    with tempfile.TemporaryDirectory() as folder:
        historical(Path(folder).resolve())
    suite = unittest.defaultTestLoader.loadTestsFromNames(['test_' + x for x in CASES])
    result = unittest.TextTestRunner(verbosity=2).run(suite)
    sys.setprofile(None)
    for name, func in sorted(seen):
        print(name, func)
    assert result.wasSuccessful() and not result.skipped


if __name__ == '__main__':
    main()
