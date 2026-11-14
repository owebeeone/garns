"""Synthetic database-schema readiness through loaded native CST consumers.

This is the current-format acceptance path, not a database backend or an SQL test.
The source stays synthetic and uses admitted schema/query/refinement constructs.
"""
from pathlib import Path
import subprocess
import sys
import unittest


SCHEMA_SOURCE = '''module Ledger[type Id] {
    public predicate NonNegative(value:Integer)=value>=0
    public intent Balance:Integer requires NonNegative
    public record Address {city:Text}
    public record Account {id:Id name:Text balance:Balance active:Boolean address:Address}
    public resource Accounts of Account {identity(id) supplied unique(name)}
    public source Incoming of Account {key(id)}
    public view Copy of Account {key(id) select {
        from Incoming as account show id=account.id,name=account.name,
        balance=account.balance,active=account.active,address=account.address}}
    public query readAccounts() {select {Accounts}}
    public query readIncoming() {select {Copy}}
}
world Schema {
    public create Ledger[Integer] as primary
    public create Ledger[Integer] as secondary
}
create Schema as schema
build mainBuild {world schema}
deployment mainDeployment {world schema}
'''


class NativeSchemaAcceptanceTests(unittest.TestCase):
    def run_schema(self, negative=False):
        script = r'''
import importlib.abc, json, sys, tempfile
from pathlib import Path
from unittest.mock import patch
class BlockSemantic(importlib.abc.MetaPathFinder):
    def find_spec(self, fullname, path=None, target=None):
        if fullname == 'garns.frontend' or fullname.startswith('garns.frontend.') or fullname == 'garns.resolved_graph.adapter':
            raise AssertionError('Python semantic implementation imported: '+fullname)
sys.meta_path.insert(0, BlockSemantic())
sys.path.insert(0, str(Path.cwd() / 'tests'))
from test_native_schema_acceptance import SCHEMA_SOURCE
from garns.parser import parse_document
from garns.native_services import check_documents, analyze_documents
from garns.resolved_graph import api
from garns.resolved_graph import native as graphs
from garns.cst import tokens
source = SCHEMA_SOURCE
negative = sys.argv[1] == 'negative'
if negative:
    source = source.replace('identity(id)', 'identity(missing)')
with tempfile.TemporaryDirectory() as directory:
    entry = (Path(directory) / 'schema.garns').resolve()
    entry.write_text(source)
    document = parse_document(source, filename=str(entry), engine='python')
    documents = {entry: document}
    entry.unlink()
    with patch('garns.parser.parse_document', side_effect=AssertionError('snapshot reparsed')), patch.object(Path, 'read_text', side_effect=AssertionError('source reread')), patch.object(Path, 'read_bytes', side_effect=AssertionError('source reread')):
        checked = check_documents(documents)
        analyzed = analyze_documents(documents, entry)
        if negative:
            expected_line = next(index for index, line in enumerate(source.splitlines(), 1)
                                 if 'resource Accounts' in line)
            for report in (checked, analyzed):
                errors = [d for d in report['diagnostics'] if d['code'] == 'E_MEMBER']
                assert errors, report['diagnostics']
                assert all(d['file'] == str(entry) and d['line'] == expected_line
                           and d['column'] >= 1 for d in errors), errors
                assert not report['passed'] and not report['complete']
            assert not analyzed['coverage_complete']
        else:
            assert checked['passed'] and checked['diagnostics'] == [], checked['diagnostics']
            # An unapplied generic definition retains honest dependent contracts.
            assert not checked['complete'] and checked['dependent_obligations']
            assert analyzed['passed'] and analyzed['complete'], analyzed['diagnostics']
            assert analyzed['coverage_complete'], analyzed['reference_groups']
            assert analyzed['dependent_obligations'] == []
            build, deployment = analyzed['analysis_targets']
            assert (build['name'], deployment['name']) == ('mainBuild', 'mainDeployment')
            assert build['worlds'][0]['reference_id'] == deployment['worlds'][0]['reference_id']
            graph = graphs.resolve_application_documents(documents, entry)
            transport = graph.to_json()
            assert json.loads(transport)['version'] == 2
            restored = graphs.from_graph_json(transport)
            for current in (graph, restored):
                world = current.world('Schema')
                assert len(current.worlds()) == 1
                account = world.find(('primary', 'Account'))
                assert isinstance(account, api.Type) and account.kind == 'record'
                fields = account.fields()
                assert [field.name for field in fields] == ['id', 'name', 'balance', 'active', 'address']
                assert all(isinstance(field, api.Field) for field in fields)
                assert [field.declared_type.name for field in fields] == ['Integer', 'Text', 'Balance', 'Boolean', 'Address']
                assert [field.name for field in fields[-1].declared_type.fields()] == ['city']
                balance = world.find(('primary', 'Balance'))
                assert isinstance(balance, api.Type) and balance.base_type.name == 'Integer'
                assert len(balance.requires) == 1
                assert 'NonNegative' in tokens(balance.requires[0].syntax)
                resource = world.find(('primary', 'Accounts'))
                assert isinstance(resource, api.Resource)
                assert resource.row_type.identity == account.identity
                assert resource.identity_paths == (('id',),)
                assert [field.identity for field in resource.fields()] == [field.identity for field in fields]
                constraints = resource.constraints()
                assert any('unique' in tokens(item) and 'name' in tokens(item) for item in constraints)
                row_id = fields[0]
                contextual = [world.find(('primary', owner, 'id')) for owner in ('Incoming', 'Copy', 'Accounts')]
                assert all(isinstance(field, api.Field) and field.declared_type.name == 'Integer' for field in contextual)
                assert len({field.identity for field in contextual}) == 3
                assert all(field.identity != row_id.identity for field in contextual)
                assert world.find(('primary', 'Incoming', 'id')).identity == contextual[0].identity
                assert world.find(('primary', 'Incoming')).kind == 'source'
                assert world.find(('primary', 'Copy')).kind == 'view'
                assert not isinstance(world.find(('primary', 'Incoming')), api.Resource)
                assert account.identity != world.find(('secondary', 'Account')).identity
                assert resource.identity != world.find(('secondary', 'Accounts')).identity
                assert world.find(('primary', 'readIncoming')).body is not None
            for path in (('primary', 'Account'), ('primary', 'Accounts'), ('primary', 'Copy', 'id')):
                assert graph.world('Schema').find(path).identity == restored.world('Schema').find(path).identity
            assert graph.world('Schema').find(('primary', 'Accounts')).constraints() == restored.world('Schema').find(('primary', 'Accounts')).constraints()
assert not any(name == 'garns.frontend' or name.startswith('garns.frontend.') or name == 'garns.resolved_graph.adapter' for name in sys.modules)
'''
        return subprocess.run([sys.executable, '-c', script, 'negative' if negative else 'positive'],
                              cwd=Path(__file__).resolve().parents[1], capture_output=True, text=True)

    def test_checked_schema_survives_current_graph_import_and_python_views(self):
        result = self.run_schema()
        self.assertEqual(result.returncode, 0, result.stderr)

    def test_invalid_schema_identity_retains_positioned_native_diagnostics(self):
        result = self.run_schema(negative=True)
        self.assertEqual(result.returncode, 0, result.stderr)


if __name__ == '__main__':
    unittest.main()
