"""Candidate data model invariants; these tests do not exercise compiler integration."""
from pathlib import Path
import unittest

from garns.frontend.module_structures import (
    AppliedPattern, ArgumentBinding, BindingEnvironment, BoundModule, BoundReference, Build, Component,
    DefinitionCache, Deployment, DuplicateName, Member, Module, Parameter,
    ParameterPattern, PartialSelector, PartialSpecialization, Provenance, Scope,
    SourceSpan, TemplateArgument, TemplateFamily, World,
    MemberKind, ModuleKind, ParameterKind, ProvenanceKind, Visibility,
)


class ModuleStructureTests(unittest.TestCase):
    def origin(self, label, *causes):
        return Provenance(ProvenanceKind.DECLARATION, SourceSpan(Path('/synthetic/model.garns'), 1, 1),
                          label, tuple(causes))

    def module(self, name, scope=None, cls=Module, parameters=()):
        return cls(symbol_id=name, name=name, origin=self.origin(name),
                   declaration_scope=scope or Scope(), parameters=parameters)

    def parameter(self, identity, name='T'):
        return Parameter(symbol_id=identity, name=name, origin=self.origin(identity),
                         parameter_kind=ParameterKind.TYPE)

    def test_lexical_lookup_shadowing_and_formals_are_not_body_members(self):
        outer = Scope()
        module = self.module('A', outer, parameters=(self.parameter('A:T'),))
        outer.declare(module)
        nested = self.module('Inner', module.member_scope)
        module.add_member(nested)
        local_t = self.parameter('Inner:T')
        nested.parameter_scope.declare(local_t)
        self.assertIs(nested.member_scope.lookup('T'), local_t)
        self.assertIs(nested.member_scope.lookup('A'), module)
        self.assertIs(module.member_scope.lookup('T'), module.parameters[0])
        self.assertEqual(module.members, [nested])
        with self.assertRaises(KeyError):
            module.member_scope.lookup_local('T')

    def test_enum_fields_reject_raw_string_categories(self):
        with self.assertRaises(TypeError):
            Module(symbol_id='Bad', name='Bad', origin=self.origin('Bad'),
                   declaration_scope=Scope(), visibility='public')
        with self.assertRaises(TypeError):
            Member(symbol_id='Bad', name='Bad', origin=self.origin('Bad'),
                   declaration_kind=MemberKind.FIELD, modifiers=frozenset({'final'}))
        with self.assertRaises(TypeError):
            Parameter(symbol_id='Bad:T', name='T', origin=self.origin('T'),
                      parameter_kind='type')

    def test_duplicate_diagnostic_retains_both_origins(self):
        scope = Scope()
        first = self.module('Item')
        second = self.module('Other')
        second.name = 'Item'
        scope.declare(first)
        with self.assertRaises(DuplicateName) as caught:
            scope.declare(second)
        self.assertIs(caught.exception.previous.origin, first.origin)
        self.assertIs(caught.exception.incoming.origin, second.origin)

    def test_world_build_and_deployment_are_module_kinds(self):
        for cls, kind in ((Module, ModuleKind.MODULE), (World, ModuleKind.WORLD),
                          (Build, ModuleKind.BUILD), (Deployment, ModuleKind.DEPLOYMENT)):
            module = self.module('Example', cls=cls)
            self.assertIsInstance(module, Module)
            self.assertEqual(module.symbol_kind, kind)

    def test_captured_bindings_use_formal_identity_not_spelling(self):
        outer_t, inner_t = self.parameter('Outer:T'), self.parameter('Inner:T')
        first = ArgumentBinding(outer_t, TemplateArgument(('type', 'Text'), 'Text'),
                                self.origin('outer argument'))
        second = ArgumentBinding(inner_t, TemplateArgument(('type', 'Integer'), 'Integer'),
                                 self.origin('inner argument', first.origin))
        captured = BindingEnvironment({outer_t.symbol_id: first})
        environment = BindingEnvironment({inner_t.symbol_id: second}, captured)
        self.assertIs(environment.lookup(outer_t), first)
        self.assertIs(environment.lookup(inner_t), second)
        with self.assertRaises(TypeError):
            environment.bindings['extra'] = first

    def test_cache_reuses_definition_but_creations_stay_distinct(self):
        module = self.module('A')
        cache = DefinitionCache()
        a = cache.intern(BoundModule(module, module, BindingEnvironment()))
        b = cache.intern(BoundModule(module, module, BindingEnvironment()))
        self.assertIs(a, b)
        first = Component(a, self.origin('first creation'))
        second = Component(b, self.origin('second creation'))
        self.assertNotEqual(first.identity, second.identity)
        self.assertIsNot(first.origin, second.origin)
        for parent in (first, second):
            parent.create_child('left', a, self.origin('left', parent.origin))
            parent.create_child('right', a, self.origin('right', parent.origin))
        children = [child for parent in (first, second)
                    for child in parent.owned_children.values()]
        self.assertEqual(len({child.identity for child in children}), 4)
        self.assertIs(children[0].owner, first)

    def test_shared_components_and_finite_reference_cycles_preserve_identity(self):
        module = self.module('A')
        bound = BoundModule(module, module, BindingEnvironment())
        first, second = Component(bound, self.origin('a')), Component(bound, self.origin('b'))
        first.share('other', second)
        second.share('other', first)
        self.assertIs(first.references['other'].references['other'], first)
        self.assertFalse(first.owned_children)
        with self.assertRaises(ValueError):
            first.create_child('other', bound, self.origin('collision'))

    def test_capture_and_selected_component_identity_distinguish_cache_keys(self):
        module = self.module('Uses')
        parameter = self.parameter('Outer:provider', 'provider')
        bound = BoundModule(module, module, BindingEnvironment())
        components = [Component(bound, self.origin(label)) for label in ('a', 'b')]
        keys = []
        for component in components:
            argument = TemplateArgument.component(component)
            binding = ArgumentBinding(parameter, argument, self.origin('supplied', component.origin))
            captured = BindingEnvironment({parameter.symbol_id: binding})
            environment = BindingEnvironment(enclosing=captured)
            keys.append(BoundModule(module, module, environment).key)
        self.assertNotEqual(*keys)
        other_scope_same_name = self.module('Other:Uses')
        other_scope_same_name.name = module.name
        self.assertNotEqual(bound.key, BoundModule(
            other_scope_same_name, other_scope_same_name, BindingEnvironment()).key)

    def test_lookup_finds_template_family_then_exact_selection_finds_body(self):
        scope = Scope()
        primary, exact = self.module('Box'), self.module('Box<Text>')
        family = TemplateFamily(symbol_id='Box:family', name='Box', origin=self.origin('family'),
                                primary=primary, full={(('type', 'Text'),): exact})
        scope.declare(family)
        found = scope.lookup('Box')
        self.assertIs(found, family)
        self.assertIs(found.select((TemplateArgument(('type', 'Text'), 'Text'),),
                                   self.origin('request')), exact)
        self.assertIs(found.select((TemplateArgument(('type', 'Integer'), 'Integer'),),
                                   self.origin('request')), primary)

    def test_partial_selection_is_an_explicit_abc_boundary_with_request_origin(self):
        class InspectingSelector(PartialSelector):
            def select(self, family, arguments, origin):
                self.request = (family, arguments, origin)
                return family.partial[0].body

        primary, partial = self.module('Box'), self.module('ListBox')
        pattern = AppliedPattern('list', (ParameterPattern(self.parameter('Box:T')),))
        family = TemplateFamily(symbol_id='Box:family', name='Box', origin=self.origin('family'),
                                primary=primary, partial=[PartialSpecialization(
                                    (pattern,), partial, self.origin('partial'))])
        request = self.origin('create', self.origin('world', self.origin('build')))
        with self.assertRaises(NotImplementedError):
            family.select((), request)
        family.selector = InspectingSelector()
        self.assertIs(family.select((), request), partial)
        self.assertIs(family.selector.request[2], request)
        self.assertEqual(request.causes[0].causes[0].label, 'build')
        with self.assertRaises(TypeError):
            PartialSelector()

    def test_nested_record_members_preserve_scope_and_source_order(self):
        module = self.module('Accounts')
        record = Member(symbol_id='Accounts:Row', name='Row', origin=self.origin('record'),
                        declaration_kind=MemberKind.RECORD, member_scope=Scope(module.member_scope))
        module.add_member(record)
        field = Member(symbol_id='Accounts:Row:id', name='id', origin=self.origin('field'),
                       declaration_kind=MemberKind.FIELD)
        record.add_member(field)
        self.assertEqual(record.members, [field])
        self.assertIs(record.member_scope.lookup_local('id'), field)
        self.assertIs(record.member_scope.lookup('Row'), record)
        with self.assertRaises(KeyError):
            module.member_scope.lookup_local('id')

    def test_bound_member_uses_retain_owner_and_request_provenance(self):
        module = self.module('Accounts')
        member = Member(symbol_id='Accounts:Rows', name='Rows', origin=self.origin('Rows'),
                        declaration_kind=MemberKind.RESOURCE)
        module.add_member(member)
        environment = BindingEnvironment()
        definition = BoundModule(module, module, environment)
        first = Component(definition, self.origin('first'))
        second = Component(definition, self.origin('second'))
        uses = [BoundReference(member, environment, self.origin('lookup', c.origin), c)
                for c in (first, second)]
        self.assertIs(uses[0].symbol, uses[1].symbol)
        self.assertNotEqual(uses[0].component.identity, uses[1].component.identity)
        self.assertIsNot(uses[0].origin, uses[1].origin)

    def test_provenance_branches_for_creation_and_external_argument(self):
        build, supplied = self.origin('build'), self.origin('external component')
        creation = self.origin('create', build)
        binding = self.origin('argument', creation, supplied)
        self.assertEqual(binding.causes, (creation, supplied))
        field = Member(symbol_id='Row:id', name='id', origin=binding, declaration_kind=MemberKind.FIELD)
        self.assertIs(field.origin.causes[0].causes[0], build)


if __name__ == '__main__':
    unittest.main()
