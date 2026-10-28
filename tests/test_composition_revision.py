"""Accepted GYLD composition syntax and identifier visibility, using synthetic models."""
from pathlib import Path
import unittest

import test_frontend as fixtures
from garns.frontend.templates import canonical


CATALOGUE = '''module Catalogue<public type Id> {
 public record Row {id:Id}
 public resource Items of Row {identity(id) supplied}
 private type Secret=Text
}'''


class CompositionRevisionTests(unittest.TestCase):
    resolve = fixtures.FrontendTests.resolve
    accepted = fixtures.FrontendTests.accepted
    rejected = fixtures.FrontendTests.rejected

    @classmethod
    def setUpClass(cls):
        cls.parser = fixtures.syntax.make_parser()

    def selected(self, resolver, name):
        scope = resolver.files[Path('/virtual/test.garns').resolve()]
        ref = scope.names[name]
        return resolver.dereference(ref, scope, ref.symbol.node)

    def member(self, resolver, ref, name):
        return resolver.dereference(resolver.member(ref, name,
            resolver.files[Path('/virtual/test.garns').resolve()], ref.symbol.node),
            resolver.files[Path('/virtual/test.garns').resolve()], ref.symbol.node)

    def test_create_export_and_import_preserve_selection(self):
        resolver, _ = self.accepted({
            'base.garns': CATALOGUE+' export create Catalogue<Text> as selected',
            'middle.garns': 'import "base.garns" as p select {export selected as again}',
            'test.garns': 'import "base.garns" as p select {selected} '
                          'import "middle.garns" as q select {again} '
                          'module Consumer {type T=again.Id}',
        })
        self.assertEqual(self.selected(resolver, 'selected').identity(),
                         self.selected(resolver, 'again').identity())

    def test_creation_requires_explicit_definition_and_binding(self):
        for source in ['create Catalogue', 'create chosen=Catalogue',
                       'export create Catalogue as',
                       'module M {export create Catalogue as item}']:
            with self.subTest(source=source):
                with self.assertRaises(fixtures.syntax.ValidationError):
                    fixtures.syntax.parse_text(source, self.parser)
        self.rejected('module A {} create A as a create a as b', 'E_CREATE_DEFINITION')

    def test_two_parents_each_own_two_children(self):
        resolver, _ = self.accepted(CATALOGUE+'''
 module Pair<module Definition> {
  public create Definition as left
  public create Definition as right
 }
 create Pair<Catalogue<Text>> as first
 create Pair<Catalogue<Text>> as second
 ''')
        items = [self.member(resolver, self.member(resolver,
            self.selected(resolver, parent), child), 'Items')
            for parent in ['first', 'second'] for child in ['left', 'right']]
        self.assertEqual(len({ref.identity() for ref in items}), 4)

    def test_public_formals_expose_values_private_formals_do_not(self):
        self.accepted('module Box<public type Id,type Hidden> {public type Copy=Hidden} '
                      'create Box<Text,Integer> as box '
                      'module Use {type A=box.Id type B=box.Copy}')
        self.rejected('module Box<type Id> {} create Box<Text> as box '
                      'module Use {type A=box.Id}', 'E_VISIBILITY')
        self.rejected('module Box<public type Id> {public type Id=Text}', 'E_DUPLICATE')

    def test_component_formal_requires_selected_provider(self):
        source = CATALOGUE+'''
 module Needs<component C:Catalogue<Text>.Surface> {
  public type Key=identity<C.Items>
 }
 create Catalogue<Text> as data
 '''
        self.accepted(source+'create Needs<data> as consumer')
        self.rejected(source+'create Needs<Catalogue<Text>> as consumer', 'E_ARGUMENT_KIND')

    def test_public_component_and_module_parameters_have_distinct_identity(self):
        resolver, _ = self.accepted(CATALOGUE+'''
 module Clone<public module Definition,public component Existing> {
  public create Definition as fresh
 }
 create Catalogue<Text> as data
 create Clone<data,data> as cloned
 ''')
        original = self.selected(resolver, 'data')
        clone = self.selected(resolver, 'cloned')
        definition = self.member(resolver, clone, 'Definition')
        self.assertEqual(self.member(resolver, clone, 'Existing').identity(), original.identity())
        self.assertFalse(definition.instance)
        self.assertEqual(canonical(resolver, self.member(resolver, definition, 'Id')).symbol.name,
                         'Text')
        self.assertNotEqual(self.member(resolver, self.member(resolver, clone, 'fresh'),
                                      'Items').identity(),
                            self.member(resolver, original, 'Items').identity())

    def test_nested_definitions_capture_types_without_creating_children(self):
        resolver, _ = self.accepted('''module Outer<type Id> {
 public module Inner<public type Extra> {public record Row {id:Id extra:Extra}}
 public create Inner<Integer> as owned
 }
 create Outer<Text> as outer
 create outer.Inner<Boolean> as independent
 ''')
        inner = self.member(resolver, self.selected(resolver, 'independent'), 'Row')
        self.assertEqual(canonical(resolver, resolver.value_type(
            self.member(resolver, inner, 'id'), inner.symbol.members, inner.symbol.node)
            ).symbol.name, 'Text')
        self.rejected('module Outer {private module Inner {}} create Outer as outer '
                      'create outer.Inner as inaccessible', 'E_VISIBILITY')

    def test_nested_outer_relation_keeps_outer_owner(self):
        resolver, _ = self.accepted('''module Outer {
 public record Row {id:Text}
 public resource Items of Row {identity(id) supplied}
 public module Inner {public type Key=identity<Items>}
 public create Inner as owned
 }
 create Outer as outer
 create outer.Inner as detached
 ''')
        outer = self.selected(resolver, 'outer')
        expected = self.member(resolver, outer, 'Items')
        for child in [self.member(resolver, outer, 'owned'), self.selected(resolver, 'detached')]:
            key = canonical(resolver, self.member(resolver, child, 'Key'))
            self.assertEqual(key.args[0].identity(), expected.identity())

    def test_shared_members_are_unqualified_and_identity_preserving(self):
        resolver, _ = self.accepted(CATALOGUE+'''
 module Reports<component C> {public shared inherit C public type Key=identity<Items>}
 create Catalogue<Text> as data
 create Reports<data> as reports
 ''')
        self.assertEqual(self.member(resolver, self.selected(resolver, 'data'), 'Items').identity(),
                         self.member(resolver, self.selected(resolver, 'reports'), 'Items').identity())

    def test_alias_selects_ambiguous_name_without_changing_qualified_paths(self):
        source = CATALOGUE+'''
 module Reports<public component L,public component R> {
  public shared inherit L
  public shared inherit R
  public alias L.Items as Items
  public alias R.Items as OtherItems
 }
 create Catalogue<Text> as left
 create Catalogue<Text> as right
 create Reports<left,right> as reports
 '''
        resolver, _ = self.accepted(source)
        reports = self.selected(resolver, 'reports')
        self.assertEqual(self.member(resolver, reports, 'Items').identity(),
                         self.member(resolver, self.selected(resolver, 'left'), 'Items').identity())
        self.assertEqual(self.member(resolver, reports, 'OtherItems').identity(),
                         self.member(resolver, self.member(resolver, reports, 'R'), 'Items').identity())
        self.rejected(source.replace('public alias L.Items as Items', '')+
                      'module Use {type K=identity<reports.Items>}', 'E_AMBIGUOUS')

    def test_alias_conflicts_cycles_and_private_sources_are_rejected(self):
        self.rejected(CATALOGUE+' create Catalogue<Text> as data module Use {'
                      'alias data.Items as X alias data.Items as X}', 'E_DUPLICATE')
        self.rejected(CATALOGUE+' create Catalogue<Text> as data module Use {'
                      'type X=Text alias data.Items as X}', 'E_DUPLICATE')
        self.rejected('module Use {alias second as first alias first as second}', 'E_ALIAS_CYCLE')
        self.rejected(CATALOGUE+' create Catalogue<Text> as data module Use {'
                      'public alias data.Secret as Leaked}', 'E_VISIBILITY')

    def test_callable_colon_contract_captures_outer_parameters(self):
        self.accepted('''module Contract<type Native,type Stored> {
 public signature Hooks {function encode(value:Native):Stored throws Text}
 requires context provider:Hooks
 requires pure function clean(value:Native):Native
 }
 create Contract<Text,Integer> as bound
 ''')
        for source in ['module M {signature S {function f() -> Text}}',
                       'module M {signature S {function f() returns Text}}']:
            with self.subTest(source=source):
                with self.assertRaises(fixtures.syntax.ValidationError):
                    fixtures.syntax.parse_text(source, self.parser)

    def test_world_root_body_shared_by_build_and_deployment(self):
        self.accepted(CATALOGUE+'''
 world Directory<type Id> {public create Catalogue<Id> as data}
 export create Directory<Text> as production
 build Server {world production language rust api async contract version 1}
 deployment Hosting {world production}
 ''')

    def test_world_dependency_direction_and_consumer_kind(self):
        self.rejected('world Root {} module Wrong {create Root as child}', 'E_WORLD_DEPENDENCY')
        self.rejected('world Root {} world Wrong {create Root as child}', 'E_WORLD_DEPENDENCY')
        self.rejected('module Data {} create Data as data build Wrong {world data}',
                      'E_CONFIGURATION_KIND')
        self.rejected('module Data {} deployment Wrong {create Data as data}',
                      'E_CONFIGURATION_KIND')
        self.rejected('world Root<type Id> {} build Wrong {world Root}', 'E_WORLD_INCOMPLETE')
        self.rejected('world Root {durability durable} build Wrong {world Root}',
                      'E_WORLD_INCOMPLETE')

    def test_multiple_world_creations_are_distinct(self):
        resolver, _ = self.accepted('world Root {} deployment Hosting {'
                                    'public create Root as east public create Root as west}')
        scope = resolver.files[Path('/virtual/test.garns').resolve()]
        hosting = scope.names['Hosting']
        self.assertNotEqual(self.member(resolver, hosting, 'east').identity(),
                            self.member(resolver, hosting, 'west').identity())

    def test_world_boundary_applies_through_aliases_and_expressions(self):
        root = 'world Root {public type Id=Text public predicate valid()=true} create Root as root '
        for consumer in ['module Wrong {alias root as selected}',
                         'module Wrong {alias root.Id as Id}',
                         'module Wrong {predicate check()=root.valid()}',
                         'world Wrong {alias root as selected}']:
            with self.subTest(consumer=consumer):
                self.rejected(root+consumer, 'E_WORLD_DEPENDENCY')

    def test_world_shared_inheritance_exposes_unqualified_members(self):
        self.accepted(CATALOGUE+'world Root {create Catalogue<Text> as data '
                      'public shared inherit data type Key=identity<Items>} create Root as root')

    def test_world_inherits_module_members_with_its_selected_owner(self):
        self.accepted(CATALOGUE+'world Root inherits Catalogue<Text> as catalogue {'
                      'type Key=identity<Items>} create Root as root build Server {world root}')
        self.accepted(CATALOGUE+'world Root<type Id>; '
                      'specialize world Root<Text> inherits Catalogue<Text> as catalogue {'
                      'type Key=identity<Items>} create Root<Text> as root')

    def test_shared_override_cannot_rebind_existing_member(self):
        self.rejected('module Base {public replaceable type Item=Text} '
                      'create Base as base module Child {public shared inherit base '
                      'public override type Item=Integer}', 'E_SHARED_OVERRIDE')

    def test_shared_inheritance_respects_protected_and_private_members(self):
        source = 'module Base {protected type Hidden=Text private type Secret=Text} '
        self.accepted(source+'create Base as base module Child {public shared inherit base '
                      'public type Exposed=Hidden} create Child as child '
                      'module Use {type T=child.Exposed}')
        self.rejected(source+'create Base as base module Child {public shared inherit base} '
                      'create Child as child module Use {type T=child.Hidden}', 'E_VISIBILITY')
        self.rejected(source+'create Base as base module Child {public shared inherit base '
                      'public type Exposed=Secret}', 'E_NAME')

    def test_diamond_deduplicates_only_identical_bound_origins(self):
        self.accepted('module Base<type T> {public type Item=T} '
                      'module Left inherits Base<Text> {} module Right inherits Base<Text> {} '
                      'module Joined inherits Left,Right {type Selected=Item}')
        self.rejected('module Base<type T> {public type Item=T} '
                      'module Left inherits Base<Text> {} module Right inherits Base<Integer> {} '
                      'module Joined inherits Left,Right {type Selected=Item}', 'E_AMBIGUOUS')
        self.accepted(CATALOGUE+'create Catalogue<Text> as data '
                      'module Joined {public shared inherit data as L '
                      'public shared inherit data as R type Key=identity<Items>}')

    def test_alias_does_not_retarget_original_member_body(self):
        resolver, _ = self.accepted('''module A {public type Item=Text public type Use=Item}
 module B {public type Item=Integer}
 create A as a create B as b
 module Joined {public shared inherit a public shared inherit b public alias b.Item as Item}
 create Joined as joined''')
        result = self.selected(resolver, 'joined')
        self.assertEqual(canonical(resolver, self.member(resolver, result, 'Item')).symbol.name,
                         'Integer')
        self.assertEqual(canonical(resolver, self.member(resolver, result, 'Use')).symbol.name,
                         'Text')

    def test_projected_recreation_keeps_external_component_dependencies(self):
        resolver, _ = self.accepted(CATALOGUE+'''
 module Consumer<public component External> {
  public create Catalogue<Integer> as owned
  public type Key=identity<External.Items>
 }
 module Factory<module Definition> {public create Definition as copy}
 create Catalogue<Text> as supplied
 create Consumer<supplied> as original
 create Factory<original> as factory''')
        original = self.selected(resolver, 'original')
        copy = self.member(resolver, self.selected(resolver, 'factory'), 'copy')
        self.assertEqual(canonical(resolver, self.member(resolver, copy, 'Key')).args[0].identity(),
                         canonical(resolver, self.member(resolver, original, 'Key')).args[0].identity())
        self.assertNotEqual(self.member(resolver, copy, 'owned').identity(),
                            self.member(resolver, original, 'owned').identity())

    def test_nested_definition_is_not_a_component_parameter(self):
        self.rejected('module Outer {public module Inner {}} '
                      'module Needs<component C> {} create Outer as outer '
                      'create Needs<outer.Inner> as wrong', 'E_ARGUMENT_KIND')

    def test_foreign_target_is_symbolic_until_creation_and_then_selected(self):
        source = CATALOGUE+'''
 module Consumer<component C:Catalogue<Text>.Surface> {
  public record Row {owner:identity<C.Items>}
 }
 world Root {create Catalogue<Text> as data create Consumer<data> as consumer}
 create Root as root'''
        self.accepted(source)
        self.rejected(CATALOGUE+'''
 module Consumer<module Definition> {public record Row {owner:identity<Definition.Items>}}
 world Root {create Consumer<Catalogue<Text>> as consumer}
 create Root as root''', 'E_OWNER_REQUIRED')

    def test_uncreated_nested_outer_owner_prevents_world_completion(self):
        self.rejected('''module Outer {
 public record Row {id:Text} public resource Items of Row {identity(id) supplied}
 public module Child {public type Key=identity<Items>}
 }
 world Root {create Outer.Child as child} create Root as root''', 'E_OWNER_REQUIRED')

    def test_infinite_latent_creation_is_rejected(self):
        self.rejected('module Loop {create Loop as child} create Loop as root', 'E_CREATION_CYCLE')

    def test_recursive_definition_can_terminate_through_specialization(self):
        self.accepted('module Chain<type T>; '
                      'specialize<type T> module Chain<list<T>> {create Chain<T> as tail} '
                      'specialize module Chain<Text> {} '
                      'create Chain<list<list<Text>>> as root')

    def test_growing_owned_arguments_hit_an_explicit_checking_limit(self):
        self.rejected('module Grow<type T> {create Grow<list<T>> as child} '
                      'create Grow<Text> as root', 'E_CREATION_LIMIT')

    def test_forward_acyclic_bindings_are_not_declaration_order_execution(self):
        self.accepted('module Provider {} module Consumer<component P> {} '
                      'world Root {create Consumer<provider> as consumer '
                      'create Provider as provider} create Root as root')

    def test_private_member_cannot_satisfy_public_component_contract(self):
        self.rejected('module Contract {public type Id=Text} module Hidden {private type Id=Text} '
                      'module Need<component C:Contract.Surface> {} create Hidden as hidden '
                      'create Need<hidden> as wrong', 'E_CONSTRAINT')

    def test_world_specialization_selects_from_public_settings(self):
        resolver, _ = self.accepted('''module Backends {public type Postgres=Text public type Mongo=Integer}
 module Settings<public type Backend> {}
 module Store<type Backend,type Id>;
 specialize<type Id> module Store<Backends.Postgres,Id> {public type Chosen=Text}
 specialize<type Id> module Store<Backends.Mongo,Id> {public type Chosen=Integer}
 world Root<module Config> {public create Store<Config.Backend,Text> as data}
 create Root<Settings<Backends.Postgres>> as sql
 create Root<Settings<Backends.Mongo>> as documents''')
        for root, expected in [('sql', 'Text'), ('documents', 'Integer')]:
            value = self.member(resolver, self.member(resolver, self.selected(resolver, root),
                                'data'), 'Chosen')
            self.assertEqual(canonical(resolver, value).symbol.name, expected)

    def test_bound_world_rejects_unresolved_specialization(self):
        self.rejected('module Store<type Backend>; world Root {create Store<Text> as data} '
                      'create Root as root', 'E_NO_SPECIALIZATION')

    def test_specialized_world_retains_kind_and_has_root_body(self):
        resolver, _ = self.accepted('''world Root<type Backend,type Id>;
 specialize<type Id> world Root<Text,Id> {public type Key=Id durability durable}
 create Root<Text,Integer> as root build Server {world root language rust}''')
        root = self.selected(resolver, 'root')
        self.assertEqual(root.symbol.kind, 'world')
        self.assertEqual(canonical(resolver, self.member(resolver, root, 'Key')).symbol.name,
                         'Integer')

    def test_existing_component_dependencies_are_checked_at_world_completion(self):
        self.rejected(CATALOGUE+'''
 module Unsafe {public type Key=identity<Catalogue<Text>.Items>}
 create Unsafe as unsafe
 world Root<component Supplied> {}
 create Root<unsafe> as root''', 'E_OWNER_REQUIRED')

    def test_unused_nested_definition_does_not_own_a_population(self):
        self.accepted(CATALOGUE+'''
 world Root {public module Unused<component C> {public type Key=identity<C.Items>}}
 create Root as root''')

    def test_component_contract_checks_callable_parameter_result_and_throws(self):
        requirement = '''module Contract {
 public signature Hooks {function convert(value:Text):Integer throws Text}
 }
 module Need<component C:Contract.Surface> {}
 '''
        for signature in ['function convert(value:Integer):Integer throws Text',
                          'function convert(value:Text):Text throws Text',
                          'function convert(value:Text):Integer throws Integer']:
            with self.subTest(signature=signature):
                self.rejected(requirement+'module Provider {public signature Hooks {'+
                              signature+'}} create Provider as provider '
                              'create Need<provider> as needs', 'E_CONSTRAINT')
        self.accepted(requirement+'create Contract as provider create Need<provider> as needs')

    def test_forwarded_public_formal_preserves_nominal_intent(self):
        self.rejected('module Types {public intent Id=Text public intent Different=Text} '
                      'module Contract<public type Id:Types.Id> {} '
                      'module Provider<public type Id> {} '
                      'module Need<component C:Contract.Surface> {} '
                      'create Provider<Types.Different> as provider '
                      'create Need<provider> as needs', 'E_CONSTRAINT')

    def test_closed_world_rejects_uncreated_inner_resource_target(self):
        self.rejected('''module Outer {public module Inner {
 public record Row {id:Text} public resource Items of Row {identity(id) supplied}
 }}
 world Root {create Outer as outer public type Key=identity<outer.Inner.Items>}
 create Root as root''', 'E_OWNER_REQUIRED')


if __name__ == '__main__':
    unittest.main()
