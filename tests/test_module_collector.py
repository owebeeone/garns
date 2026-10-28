"""Positioned parser documents populate the candidate model without instantiation."""
from pathlib import Path
import unittest

from garns import make_parser, parse_text, tree_document
from garns.frontend.module_collector import collect_modules
from garns.frontend.module_structures import (
    Build, Component, Deployment, MemberKind, Module, ParameterKind,
    TemplateFamily, Visibility, World, DeclarationModifier,
)


class ModuleCollectorTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.parser = make_parser()

    def collect(self, source, name='/synthetic/collector.garns'):
        path = Path(name).resolve()
        document = tree_document(parse_text(source, self.parser), source, str(path))
        result = collect_modules({path: document})
        return result, result.files[path]

    def test_nested_scopes_forward_references_order_and_source_locations(self):
        source = ('export module Outer<public type T> {\n'
                  ' module Inner {record Row {id:T} create Later as child}\n'
                  ' module Later {}\n}')
        result, file = self.collect(source)
        self.assertTrue(result.passed, result.diagnostics)
        family = file.scope.lookup('Outer')
        self.assertIsInstance(family, TemplateFamily)
        outer = family.primary
        inner = outer.member_scope.lookup_local('Inner')
        later = outer.member_scope.lookup_local('Later')
        self.assertIs(inner.member_scope.lookup('Later'), later)
        self.assertIs(inner.member_scope.lookup('T'), outer.parameters[0])
        self.assertTrue(outer.parameters[0].public)
        self.assertEqual([item.name for item in outer.members], ['Inner', 'Later'])
        row = inner.member_scope.lookup_local('Row')
        field = row.member_scope.lookup_local('id')
        self.assertEqual(field.origin.site.line, 2)
        self.assertIs(field.declaration_scope.lookup('T'), outer.parameters[0])
        self.assertEqual(inner.origin.site.column, 2)
        self.assertIs(inner.origin.causes[0], outer.origin)
        self.assertIs(outer.parameters[0].origin.causes[0], outer.origin)
        self.assertEqual(inner.member_scope.lookup_local('child').declaration_kind,
                         MemberKind.CREATE)
        self.assertFalse(any(isinstance(item, Component) for item in result.modules))

    def test_module_kinds_and_exported_creation_are_preserved(self):
        result, file = self.collect(
            'world Root<type T> {public type Id=T} '
            'export create Root<Text> as selected '
            'build Code {world selected} deployment Hosting {world selected}')
        self.assertTrue(result.passed, result.diagnostics)
        self.assertIsInstance(file.scope.lookup('Root').primary, World)
        self.assertIsInstance(file.scope.lookup('Code'), Build)
        self.assertIsInstance(file.scope.lookup('Hosting'), Deployment)
        creation = file.scope.lookup('selected')
        self.assertEqual(creation.declaration_kind, MemberKind.CREATE)
        self.assertTrue(creation.exported)
        self.assertEqual(creation.syntax['node'], 'create_decl')

    def test_visibility_modifiers_and_template_parameter_kinds_are_enums(self):
        result, file = self.collect(
            'module M<public type T, module Maker<type U>, component C> {'
            ' public replaceable type Id=T private final type Hidden=T}')
        self.assertTrue(result.passed, result.diagnostics)
        module = file.scope.lookup('M').primary
        self.assertEqual([p.parameter_kind for p in module.parameters],
                         [ParameterKind.TYPE, ParameterKind.MODULE_FAMILY, ParameterKind.COMPONENT])
        self.assertEqual(module.parameters[1].parameters[0].name, 'U')
        member = module.member_scope.lookup_local('Id')
        self.assertIs(member.visibility, Visibility.PUBLIC)
        self.assertEqual(member.modifiers, frozenset({DeclarationModifier.REPLACEABLE}))
        hidden = module.member_scope.lookup_local('Hidden')
        self.assertIs(hidden.visibility, Visibility.PRIVATE)
        self.assertEqual(hidden.modifiers, frozenset({DeclarationModifier.FINAL}))

    def test_specializations_are_collected_without_unsafe_syntactic_cache_keys(self):
        result, file = self.collect(
            'specialize module Box<Text> {public type Result=Text} '
            'module Box<type T> {public type Result=T} '
            'specialize<type U> module Box<list<U>> {public type Result=U}')
        self.assertTrue(result.passed, result.diagnostics)
        family = file.scope.lookup('Box')
        self.assertIsInstance(family, TemplateFamily)
        self.assertEqual(len(result.specializations), 2)
        self.assertEqual(result.specializations[0].body.parameters, ())
        self.assertEqual(result.specializations[1].body.parameters[0].name, 'U')
        self.assertIs(result.specializations[0].declaration_scope, file.scope)
        self.assertEqual(family.full, {})
        self.assertEqual(family.partial, ())
        self.assertEqual(result.specializations[0].target_syntax['node'], 'type_ref')

    def test_duplicate_diagnostics_preserve_both_locations_and_continue(self):
        result, file = self.collect('module A {}\nmodule A {}\nmodule B {}')
        self.assertFalse(result.passed)
        diagnostic = result.diagnostics[0]
        self.assertEqual(diagnostic.code, 'E_COLLECT_DUPLICATE')
        self.assertEqual(diagnostic.origin.site.line, 2)
        self.assertEqual(diagnostic.related[0].site.line, 1)
        self.assertIsInstance(file.scope.lookup('B'), Module)

    def test_duplicate_formals_report_instead_of_crashing_collection(self):
        result, file = self.collect('module Bad<type T,type T> {} module Good {}')
        self.assertFalse(result.passed)
        self.assertEqual(result.diagnostics[0].code, 'E_COLLECT_DUPLICATE')
        self.assertIsInstance(file.scope.lookup('Good'), Module)

    def test_imports_exports_and_anonymous_rules_do_not_lift_reference_names(self):
        result, file = self.collect(
            'import "other.garns" as Other export Other '
            'module M {record Row {id:Text rule:id==id rule:id==id} '
            'operation Echo(value:Text) {returns {value}}}')
        self.assertTrue(result.passed, result.diagnostics)
        self.assertEqual(len(file.imports), 1)
        self.assertEqual(len(file.exports), 1)
        self.assertEqual(file.scope.lookup('Other').declaration_kind, MemberKind.IMPORT)
        module = file.scope.lookup('M')
        row = module.member_scope.lookup_local('Row')
        self.assertEqual([item.declaration_kind for item in row.members],
                         [MemberKind.FIELD, MemberKind.RULE, MemberKind.RULE])
        self.assertNotIn('id', module.member_scope.names)
        echo = module.member_scope.lookup_local('Echo')
        self.assertEqual(echo.member_scope.lookup_local('value').declaration_kind,
                         MemberKind.PARAMETER)

    def test_rejects_nonpositioned_input_instead_of_inventing_locations(self):
        with self.assertRaises(ValueError):
            collect_modules({Path('bad'): {'root': {'node': 'start'}}})


if __name__ == '__main__':
    unittest.main()
