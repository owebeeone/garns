"""Target metadata binds through ordinary templates without backend policy."""
from pathlib import Path
import unittest
from garns.parser import make_parser, parse_text, tree_document
from garns.frontend.resolver import Resolver
from garns.frontend.module_collector import collect_modules
from garns.frontend.module_creation import create_components
from garns.frontend.instantiation_context import Severity
from garns.resolved_graph import from_documents
from garns.values import StringValue

LIB = """
module prefix {} module postfix {}
module Tag<public value Name:Text,public module Position=prefix> {}
module Schema<public value Name:Text,public module Position=prefix> {}
module Name<public value Name:Text> {}
"""

class TargetNamingTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.parser = make_parser()

    def documents(self, source):
        path = Path('target-naming.garns').resolve()
        return path, {path: tree_document(parse_text(source, self.parser), source, str(path))}

    def test_creator_binding_and_no_metadata_allocation_both_routes(self):
        source = LIB + '\n        module Data {}\n        module Outer<value Label:Text> {\n            public create Data as child target_scope Tag::<Label+"_child">\n        }\n        export create Outer::<"crm"> as selected target_scope Schema::<"outer">\n        '
        _, docs = self.documents(source)
        r = Resolver(docs)
        self.assertEqual(r.run()['diagnostics'], [])
        self.assertEqual({v.symbol.name for v in r.components.values()}, {'Outer', 'Data'})
        self.assertEqual({a.symbol.name for a, _ in r.target_scopes.values()}, {'Tag','Schema'})
        self.assertIn(StringValue('crm_child'), [a.args[0].symbol.constant for a, _ in r.target_scopes.values()])
        context = create_components(collect_modules(docs))
        self.assertEqual([d for d in context.diagnostics if d.severity is Severity.ERROR], [])
        self.assertEqual(len(context.target_scopes), 2)
        self.assertEqual({v.declaration.name for v in context.target_scopes.values()}, {'Tag','Schema'})
        with self.assertRaises(TypeError):
            context.target_scopes['bad'] = None

    def test_resource_view_preserves_owner_order_and_bindings(self):
        source = LIB + '\n        module Data<value TableName:Text> {\n            public record Row {Id:Integer}\n            public resource Accounts of Row target_name Name::<TableName> {identity(Id) supplied}\n        }\n        module Outer<value Label:Text> {\n            public create Data::<Label> as data target_scope Tag::<Label,postfix>\n        }\n        world App {\n            public create Outer::<"personal"> as personal target_scope Schema::<"crm">\n            public create Outer::<"company"> as company target_scope Tag::<"business">\n        }\n        create App as app\n        build mainBuild {world app}\n        '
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

    def test_invalid_attachments_are_resolution_errors(self):
        for expression in ('Integer', 'Missing', 'Tag::<1>', 'Tag', 'prefix::<1>'):
            with self.subTest(expression=expression):
                _, docs = self.documents(LIB+'module Data {} export create Data as x target_scope '+expression)
                self.assertTrue(Resolver(docs).run()['diagnostics'])
                context = create_components(collect_modules(docs))
                self.assertTrue([d for d in context.diagnostics if d.severity is Severity.ERROR])

    def test_defaults_custom_modules_aliases_and_specializations(self):
        source = LIB + '\n        module Custom<value N:Text> {}\n        specialize module Custom::<"crm"> {}\n        alias Selected = Custom::<"c"+"rm">\n        module Data {}\n        export create Data as a target_scope Tag::<"crm">\n        export create Data as b target_scope Tag::<"crm",prefix>\n        export create Data as c target_scope Selected\n        '
        _, docs = self.documents(source)
        r = Resolver(docs)
        self.assertEqual(r.run()['diagnostics'], [])
        scopes = list(r.target_scopes.values())
        self.assertEqual(scopes[0][0].identity(), scopes[1][0].identity())
        context = create_components(collect_modules(docs))
        self.assertEqual([d for d in context.diagnostics if d.severity is Severity.ERROR], [])
        values = list(context.target_scopes.values())
        self.assertEqual(values[0].key, values[1].key)

    def test_imported_modules_and_forwarded_scope_parameter(self):
        entry, docs = self.documents('\n        import "naming.garns" as naming\n        module Data {public record Row {Id:Integer}\n            public resource Rows of Row target_name naming.Name::<"Legacy"> {identity(Id) supplied}}\n        module Outer<module Scope> {public create Data as data target_scope Scope}\n        world App {public create Outer::<naming.Tag::<"crm">> as selected}\n        create App as app build mainBuild {world app}\n        ')
        library = entry.with_name('naming.garns')
        source = LIB.replace('module ', 'export module ').replace('public export module', 'public module')
        docs[library] = tree_document(parse_text(source, self.parser), source, str(library))
        resource, = from_documents(docs, entry).world('App').resources()
        self.assertEqual(resource.target_name.module.arguments[0].constant_value, StringValue('Legacy'))
        scope, = resource.target_scopes
        self.assertEqual(scope.module.arguments[0].constant_value, StringValue('crm'))
        self.assertEqual(scope.module.arguments[1].name, 'prefix')

    def test_candidate_resource_name_binding_retains_resource_semantics_limit(self):
        _, docs = self.documents(LIB+'\n        module Data<value Label:Text> {public record Row {Id:Integer}\n            public resource Rows of Row target_name Name::<Label> {identity(Id) supplied}}\n        export create Data::<"Legacy"> as selected\n        ')
        context = create_components(collect_modules(docs))
        names = list(context.target_names.values())
        self.assertEqual(len(names), 1)
        self.assertEqual(names[0].declaration.name, 'Name')
        self.assertIn('resource', ' '.join(d.message for d in context.diagnostics if d.severity is Severity.ERROR))

    def test_component_and_nonmodule_parameter_rejected(self):
        for source in (
            LIB+'module Data {} create prefix as policy export create Data as x target_scope policy',
            LIB+'module Data<type T> {create prefix as x target_scope T} export create Data::<Integer> as selected',
            LIB+'module Data {record Row {Id:Integer} resource Rows of Row target_name Integer {identity(Id) supplied}} export create Data as selected',
        ):
            with self.subTest(source=source):
                _, docs = self.documents(source)
                self.assertTrue(Resolver(docs).run()['diagnostics'])
                context = create_components(collect_modules(docs))
                self.assertTrue([d for d in context.diagnostics if d.severity is Severity.ERROR])

    def test_shared_provider_keeps_its_own_scope_across_worlds(self):
        source = LIB+'\n        module Data {public record Row {Id:Integer}\n            public resource Rows of Row {identity(Id) supplied}}\n        create Data as sharedData target_scope Tag::<"shared">\n        world First {public shared inherit sharedData}\n        world Second {public shared inherit sharedData}\n        create First as first target_scope Tag::<"first">\n        create Second as second target_scope Tag::<"second">\n        build mainBuild {world first} deployment mainDeployment {world second}\n        '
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

    def test_forwarded_module_parameter_both_routes(self):
        _, docs = self.documents(LIB+'\n        module Data {}\n        module Outer<module Scope> {public create Data as child target_scope Scope}\n        export create Outer::<Tag::<"crm">> as selected\n        ')
        r = Resolver(docs)
        self.assertEqual(r.run()['diagnostics'], [])
        self.assertIn(StringValue('crm'), [a.args[0].symbol.constant for a,_ in r.target_scopes.values() if a.args])
        context = create_components(collect_modules(docs))
        self.assertEqual([d for d in context.diagnostics if d.severity is Severity.ERROR], [])
        self.assertEqual(len(context.target_scopes), 1)
