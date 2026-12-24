"""Retained graph visitors, static path locations and template syntax checks."""
import re
import test_frontend
import unittest
from pathlib import Path

from garns.constant_types import BooleanValue, IntegerValue, StringValue, ListValue, ValueKind
from garns.cst import children, static_names, static_path_uses, require_static_names, CSTError
from garns.parser import parse_document
from garns.resolved_graph import from_documents, ExpressionVisitor, NameExpression
from garns._snapshot import snapshots


LIB = '\nmodule prefix {} module postfix {}\nmodule Tag[public value Name:Text,public module Position=prefix] {}\nmodule Schema[public value Name:Text,public module Position=prefix] {}\nmodule Name[public value Name:Text] {}\n'
FAMILIES = ('module', 'world', 'build', 'deployment', 'type', 'intent',
            'record', 'trait', 'value', 'recipe read', 'recipe mutate', 'profile', 'alias')


class NativeGraphObservations(unittest.TestCase):
    def documents(self, source):
        path = Path('target-naming.garns').resolve()
        return path, {path: parse_document(source, str(path))}

    def test_resource_view_preserves_owner_order_and_bindings(self):
        source = LIB + '\n        module Data[value TableName:Text] {\n            public record Row {Id:Integer}\n            public resource Accounts of Row target_name Name[TableName] {identity(Id) supplied}\n        }\n        module Outer[value Label:Text] {\n            public create Data[Label] as data target_scope Tag[Label,postfix]\n        }\n        world App {\n            public create Outer["personal"] as personal target_scope Schema["crm"]\n            public create Outer["company"] as company target_scope Tag["business"]\n        }\n        create App as app\n        build mainBuild {world app}\n        '
        entry, docs = self.documents(source)
        graph = from_documents(docs, entry)
        resources = sorted(graph.world('App').resources(), key=lambda r:r.path)
        self.assertEqual(len(resources), 2)
        for resource in resources:
            label = resource.path[1]
            self.assertEqual(resource.name, 'Accounts')
            self.assertEqual(resource.row_type.name, 'Row')
            self.assertEqual(resource.target_name.module.arguments[0].constant_value, StringValue(label))
            scopes = resource.target_scopes
            self.assertEqual(len(scopes), 2)
            self.assertEqual(scopes[0].owner_path, ('app',label))
            self.assertEqual(scopes[1].owner_path, ('app',label,'data'))
            self.assertEqual(scopes[1].module.arguments[1].name, 'postfix')
            self.assertEqual(resource.target_name.owner_path, resource.path)
            with self.assertRaises(TypeError):
                scopes[0].origin['file'] = 'changed'

    def test_shared_provider_keeps_its_own_scope_across_worlds(self):
        source = LIB+'\n        module Data {public record Row {Id:Integer}\n            public resource Rows of Row {identity(Id) supplied}}\n        create Data as sharedData target_scope Tag["shared"]\n        world First {public shared inherit sharedData}\n        world Second {public shared inherit sharedData}\n        create First as first target_scope Tag["first"]\n        create Second as second target_scope Tag["second"]\n        build mainBuild {world first} deployment mainDeployment {world second}\n        '
        entry, docs = self.documents(source)
        graph = from_documents(docs, entry)
        left, = graph.world('First').resources()
        right, = graph.world('Second').resources()
        self.assertEqual(left.identity, right.identity)
        for resource in (left,right):
            scope, = resource.target_scopes
            self.assertEqual(scope.owner_path, ('sharedData',))
            self.assertEqual(scope.module.arguments[0].constant_value, StringValue('shared'))
            self.assertIsNone(resource.target_name)

    def test_imported_modules_and_forwarded_scope_parameter(self):
        entry, docs = self.documents('\n        import "naming.garns" as naming\n        module Data {public record Row {Id:Integer}\n            public resource Rows of Row target_name naming.Name["Legacy"] {identity(Id) supplied}}\n        module Outer[module Scope] {public create Data as data target_scope Scope}\n        world App {public create Outer[naming.Tag["crm"]] as selected}\n        create App as app build mainBuild {world app}\n        ')
        library = entry.with_name('naming.garns')
        source = LIB.replace('module ', 'export module ').replace('public export module', 'public module')
        docs[library] = parse_document(source, str(library))
        resource, = from_documents(docs, entry).world('App').resources()
        self.assertEqual(resource.target_name.module.arguments[0].constant_value, StringValue('Legacy'))
        scope, = resource.target_scopes
        self.assertEqual(scope.module.arguments[0].constant_value, StringValue('crm'))
        self.assertEqual(scope.module.arguments[1].name, 'prefix')

    def test_grammar_template_inventory_matches_acceptance_matrix(self):
        grammar = (Path(__file__).parents[1]/'garns/grammar.lark').read_text(encoding='utf-8')
        productions = re.findall(r'^([a-z]\w*):([^\n]*(?:\n[ \t]+\|[^\n]*)*)', grammar, re.M)
        admitted = {name for name, body in productions if re.search(r'\btemplate_parameters\b', body)}
        admitted -= {'specialization_decl', 'template_parameter'}
        names = {'type': 'alias_decl', 'alias': 'name_alias_decl',
                 'recipe read': 'recipe_decl', 'recipe mutate': 'recipe_decl'}
        self.assertEqual(admitted, {names.get(kind, kind+'_decl') for kind in FAMILIES} | {'concept_decl'})

    def test_large_integer_identity_is_exact_recursive_and_visible_in_selected_graph(self):
        large = (10**10-1)**450
        path = Path('large-identity.garns').resolve()
        computed = '*'.join(['9999999999']*450)
        source = ('module Data[value Values:list[Integer]] {public record Row {Id:Integer} public resource Rows of Row {identity(Id) supplied}} world App {public create Data[['+computed+']] as data} create App as app build mainBuild {world app}')
        docs = {path: parse_document(source, str(path))}
        world = from_documents(docs, path).world('App')
        rows, = world.resources()
        _, value = rows.bindings[0]
        self.assertEqual(value.constant_value.items[0].value, large)
        self.assertEqual(rows.identity, world.resources()[0].identity)
        self.assertIsInstance(hash(value.identity), int)

    def test_visitor_exposes_values_aliases_and_authored_requires_tree(self):
        source = ('module Data[value Limit:Integer,value Label:Text,value Numbers:list[Integer]] {public intent Name:Text requires length($)<=Limit public alias NameAlias=Name; public alias Setting=Label; public alias Items[type T] =list[T]; public record Row {Id:Integer name:NameAlias numbers:Items[Integer]} public resource Rows of Row {identity(Id) supplied}} world App {public create Data[1+2,"e"+"\\u0301",[1,2]] as data} create App as app build mainBuild {world app}')
        path = Path('visitor-acceptance.garns').resolve()
        document = parse_document(source, str(path))
        world = from_documents({path: document}, path).world('App')
        rows, = world.resources()
        actuals = {formal.name: actual.constant_value for formal, actual in rows.bindings}
        self.assertEqual(actuals, {'Limit': IntegerValue(3), 'Label': StringValue('\u00e9'),
                                  'Numbers': ListValue(ValueKind.INTEGER, (IntegerValue(1), IntegerValue(2)))})
        aliases = {item.name: item for item in world.declarations() if item.kind == 'name_alias'}
        self.assertEqual(aliases['NameAlias'].path, ('app', 'data', 'NameAlias'))
        self.assertEqual(aliases['NameAlias'].alias_target.identity, world.find(('data', 'Name')).identity)
        self.assertEqual(aliases['Setting'].alias_target.constant_value, StringValue('\u00e9'))
        self.assertIsNone(aliases['Items'].alias_target)
        self.assertEqual(world.find(('data', 'Setting')).constant_value, StringValue('\u00e9'))
        numbers = next(field for field in rows.fields() if field.name == 'numbers')
        self.assertEqual(numbers.declared_type.name, 'Items')
        self.assertEqual(numbers.declared_type.alias_target.name, 'list')
        self.assertEqual([argument.name for argument in numbers.declared_type.arguments], ['Integer'])
        self.assertEqual([argument.name for argument in numbers.declared_type.alias_target.arguments], ['Integer'])
        names = []
        class Names(ExpressionVisitor):
            def visit_name(self, expression):
                names.append(expression)
                super().visit_name(expression)
        requirement, = world.find(('data', 'Name')).requires
        requirement.accept(Names())
        limit, = [node for node in names if node.referenced_declaration.name == '<constant>']
        self.assertIsInstance(limit, NameExpression)
        self.assertEqual(limit.referenced_declaration.constant_value, IntegerValue(3))
        self.assertEqual(requirement.syntax_kind, 'boolean_sequence')
        self.assertEqual(requirement.syntax['children'][0]['node'], 'comparison')
        self.assertIn('Limit', str(requirement.syntax))
        with self.assertRaises(TypeError):
            requirement.syntax['node'] = 'number'


class NativeStaticPaths(unittest.TestCase):
    def documents(self, source):
        path=Path('static-shape-synthetic.garns').resolve()
        return {path:parse_document(source,str(path))}

    def rejected(self, source, offending):
        documents=self.documents(source)
        report=snapshots(documents).check()
        errors=[d for d in report['diagnostics'] if d['code']=='E_STATIC_PATH']
        self.assertTrue(errors,report['diagnostics'])
        offset=source.index(offending)
        line=source.count('\n',0,offset)+1
        column=offset-source.rfind('\n',0,offset)
        self.assertTrue(any((d['line'],d['column'])==(line,column)for d in errors),errors)
        self.assertFalse(any(d['code']=='E_INTERNAL'for d in report['diagnostics']))
    def test_field_binding_labels_reject_all_nonstatic_suffixes(self):
        for label in ['x()','x[0]','x[Integer]']:
            with self.subTest(label=label):
                self.rejected('module M {\nrecord R{x:Integer}\noperation P(){effects{new R{'+label+' =1}}}}',label)

    def test_alias_as_rejects_call_index_and_application(self):
        for target in ['A()','A[0]','A[Integer]']:
            with self.subTest(target=target):
                self.rejected('module A[type T]{}\nalias '+target+' as B',target)

    def test_keys_dependencies_and_configuration_slots(self):
        cases=[
            ('module M{record R{x:Integer} resource Rows of R{identity(x()) supplied}}','x()'),
            ('module M{record R{x:Integer} source S of R{key(x[0])}}','x[0]'),
            ('module M{record R{x:Integer} source S of R{key(x)} query Read(){depends{S[Integer]} select{S}}}','S[Integer]'),
            ('world App{} create App as app build mainBuild{world app()}','app()'),
            ('module M{} create M as app deployment mainDeployment{binding app[0] with read}','app[0]'),
            ('module A{} module B{shared inherit A()}','A()'),
        ]
        for source,offending in cases:
            with self.subTest(offending=offending,source=source):
                self.rejected(source,offending)

    def test_shape_errors_are_hard_even_in_unused_generic_specializations(self):
        self.rejected('module P{} module F[module M]{} specialize[module M] module F[M]{alias M() as Invalid} create F[P] as selected','M()')

    def test_plain_dotted_labels_and_alias_controls(self):
        for source in [
            'module M{record Address{x:Integer} record R{address:Address} operation P(){effects{new R{address.x=1}}}}',
            'module A{} alias A as B create B as selected',
            'module Box[type T]{public type Item=T} alias Applied=Box[Integer]; create Applied as selected',
        ]:
            with self.subTest(source=source):
                documents=self.documents(source)
                self.assertEqual(snapshots(documents).check()['diagnostics'], [])

    def test_dynamic_lineage_remains_conservative_and_placement_wildcard_is_sibling(self):
        document=next(iter(self.documents('alias Result=Rows[Integer]().field;').values()))
        self.assertEqual(list(static_path_uses(document['root'])),[])
        pending=[document['root']];path=None
        while pending:
            node=pending.pop()
            if node.get('node')=='path':path=node;break
            pending.extend(children(node))
        self.assertIsNone(static_names(path))
        with self.assertRaises(CSTError):require_static_names(path)
        document=next(iter(self.documents('deployment D{authority Zones.Eu for app.*}').values()))
        paths=[require_static_names(node)for node,role in static_path_uses(document['root'])]
        self.assertIn(('Zones','Eu'),paths)
        self.assertIn(('app',),paths)

    def test_accounting_rejects_nonstatic_keys_before_extracting_names(self):
        import tempfile
        from tools.check_public_inventory import declarations
        from garns.parser import ValidationError
        with tempfile.TemporaryDirectory() as folder:
            path=Path(folder)/'schema.garns'
            source='module M{\nrecord R{x:Integer} resource Rows of R{identity(x()) supplied}}'
            path.write_text(source,encoding='utf-8')
            with self.assertRaises(ValidationError) as caught:
                declarations(Path(folder))
            self.assertEqual(caught.exception.line,2)
            self.assertEqual(caught.exception.column,source.splitlines()[1].index('x()')+1)
            self.assertIn(str(path),str(caught.exception))
            path.write_text(source.replace('x()','x'),encoding='utf-8')
            authored=declarations(Path(folder))
            self.assertEqual(authored[(path.resolve(),'M','Rows')]['key_fields'],['x'])


ALIASES = 'module Scalars {public intent UserId:Text public intent IssueId:Text}\nmodule Rows[public component S:Scalars.Surface] {\n public record Issue {id:S.IssueId}\n public resource Issues of Issue {identity(id) supplied}\n public record Assignment {issue:identity[Issues] assignee:S.UserId}\n public resource Assignments of Assignment {identity(issue,assignee) natural}\n}\nmodule Bundle {\n public create Scalars as S\n public alias S as Same\n public create Rows[Same] as Work\n}\nmodule Actions[component D:Bundle.Surface] {\n requires context actor:D.S.UserId\n query Assigned() {from D.Work.Assignments as assignment\n  join D.Work.Issues as issue on issue.id == assignment.issue.id\n  where assignment.assignee == actor show selectedIssue=issue.id}\n}\ncreate Bundle as east create Bundle as west\ncreate Actions[east] as eastActions create Actions[west] as westActions\n'


class ReceiverEvidence(unittest.TestCase):
    resolve = test_frontend.FrontendTests.resolve
    accepted = test_frontend.FrontendTests.accepted

    def test_concept_values_retain_their_receiver(self):
        for receiver in ('one', 'two'):
            with self.subTest(receiver=receiver):
                source = ('concept Enabled[component M] = evaluate(M.enabled) '
                          'module Data[type T,public value enabled:Boolean] {'
                          'signature Contract {function ping():Boolean} requires context worker:Contract} '
                          'world App {public create Data[Text,true] as one '
                          'public create Data[Integer,false] as two public alias One=Enabled[one]; '
                          'public alias Two=Enabled[two]; operation run() {returns {'
                          +receiver+'.worker.ping()}}} create App as app build mainBuild {world app}')
                path = Path('/virtual/test.garns')
                documents = {path: parse_document(source, str(path))}
                report = snapshots(documents).analyze(str(path))
                self.assertEqual(report['diagnostics'], [])
                used = [edge['target']['path'] for edge in report['reference_edges']
                        if edge['target']['role_owner'] and edge.get('signature')]
                self.assertEqual(used, [['app', receiver, 'ping']])
                world = from_documents(documents, path).world('App')
                self.assertEqual([world.find((name,)).constant_value for name in ('One', 'Two')],
                                 [BooleanValue(True), BooleanValue(False)])

    def assert_reads(self, source, expected):
        _, report = self.accepted(source)
        relations = {tuple(item['relation']['path']): item['relation']['reference_id']
                     for item in report['relation_checks']}
        reads = [item for item in report['read_dependencies'] if len(item['read']['path']) > 1]
        self.assertCountEqual([tuple(item['read']['path']) for item in reads], expected.keys())
        seen = set()
        for item in reads:
            self.assertTrue(item['fully_instantiated'])
            parent, targets = expected[tuple(item['read']['path'])]
            closure = {entry['name']: entry['reference_id'] for entry in item['dependency_closure']}
            self.assertEqual(closure, {name: relations[parent+(name,)] for name in targets})
            self.assertTrue(seen.isdisjoint(closure.values()))
            seen.update(closure.values())

    def test_inherited_read_retains_selected_relation_instances(self):
        self.assert_reads(
            'module M {public record R {id:Text; name:Text} public source S of R {key(id)} '
            'public view V of R {key(id) select {from S as s show id=s.id,name=s.name}} } '
            'module Child inherits M {public query read() {select {V}}} '
            'create Child as one create Child as two',
            {(owner, 'read'): ((owner,), ('V', 'S')) for owner in ('one', 'two')})

    def test_assigned_actions_follow_their_own_aliased_relationships(self):
        self.assert_reads(ALIASES, {(side+'Actions', 'Assigned'):
                                   ((side, 'Work'), ('Issues', 'Assignments'))
                                   for side in ('east', 'west')})
