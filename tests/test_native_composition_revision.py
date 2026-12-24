"""Accepted GYLD composition syntax and identifier visibility, using synthetic models."""
import unittest

import test_frontend as fixtures


CATALOGUE = 'module Catalogue[public type Id] {\n public record Row {id:Id}\n public resource Items of Row {identity(id) supplied}\n private type Secret=Text\n}'


class CompositionRevisionTests(unittest.TestCase):
    resolve = fixtures.FrontendTests.resolve
    accepted = fixtures.FrontendTests.accepted
    rejected = fixtures.FrontendTests.rejected

    def test_creation_requires_explicit_definition_and_binding(self):
        for source in ['create Catalogue', 'create chosen=Catalogue',
                       'export create Catalogue as',
                       'module M {export create Catalogue as item}']:
            with self.subTest(source=source):
                with self.assertRaises(fixtures.syntax.ValidationError):
                    fixtures.syntax.parse_document(source)
        self.rejected('module A {} create A as a create a as b', 'E_CREATE_DEFINITION')

    def test_public_formals_expose_values_private_formals_do_not(self):
        self.accepted('module Box[public type Id,type Hidden] {public type Copy=Hidden} create Box[Text,Integer] as box module Use {type A=box.Id type B=box.Copy}')
        self.rejected('module Box[type Id] {} create Box[Text] as box module Use {type A=box.Id}', 'E_VISIBILITY')
        self.rejected('module Box[public type Id] {public type Id=Text}', 'E_DUPLICATE')

    def test_component_formal_requires_selected_provider(self):
        source = CATALOGUE+'\n module Needs[component C:Catalogue[Text].Surface] {\n  public type Key=identity[C.Items]\n }\n create Catalogue[Text] as data\n '
        self.accepted(source+'create Needs[data] as consumer')
        self.rejected(source+'create Needs[Catalogue[Text]] as consumer', 'E_ARGUMENT_KIND')

    def test_alias_conflicts_cycles_and_private_sources_are_rejected(self):
        self.rejected(CATALOGUE+' create Catalogue[Text] as data module Use {alias data.Items as X alias data.Items as X}', 'E_DUPLICATE')
        self.rejected(CATALOGUE+' create Catalogue[Text] as data module Use {type X=Text alias data.Items as X}', 'E_DUPLICATE')
        self.rejected('module Use {alias second as first alias first as second}', 'E_ALIAS_CYCLE')
        self.rejected(CATALOGUE+' create Catalogue[Text] as data module Use {public alias data.Secret as Leaked}', 'E_VISIBILITY')

    def test_callable_colon_contract_captures_outer_parameters(self):
        self.accepted('module Contract[type Native,type Stored] {\n public signature Hooks {function encode(value:Native):Stored throws Text}\n requires context provider:Hooks\n requires pure function clean(value:Native):Native\n }\n create Contract[Text,Integer] as bound\n ')
        for source in ['module M {signature S {function f() -> Text}}',
                       'module M {signature S {function f() returns Text}}']:
            with self.subTest(source=source):
                with self.assertRaises(fixtures.syntax.ValidationError):
                    fixtures.syntax.parse_document(source)

    def test_world_root_body_shared_by_build_and_deployment(self):
        self.accepted(CATALOGUE+'\n world Directory[type Id] {public create Catalogue[Id] as data}\n export create Directory[Text] as production\n build Server {world production language rust api async contract version 1}\n deployment Hosting {world production}\n ')

    def test_world_dependency_direction_and_consumer_kind(self):
        self.rejected('world Root {} module Wrong {create Root as child}', 'E_WORLD_DEPENDENCY')
        self.rejected('world Root {} world Wrong {create Root as child}', 'E_WORLD_DEPENDENCY')
        self.rejected('module Data {} create Data as data build Wrong {world data}',
                      'E_CONFIGURATION_KIND')
        self.rejected('module Data {} deployment Wrong {create Data as data}',
                      'E_CONFIGURATION_KIND')
        self.rejected('world Root[type Id] {} build Wrong {world Root}', 'E_WORLD_INCOMPLETE')
        self.rejected('world Root {durability durable} build Wrong {world Root}',
                      'E_WORLD_INCOMPLETE')

    def test_world_boundary_applies_through_aliases_and_expressions(self):
        root = 'world Root {public type Id=Text public predicate valid()=true} create Root as root '
        for consumer in ['module Wrong {alias root as selected}',
                         'module Wrong {alias root.Id as Id}',
                         'module Wrong {predicate check()=root.valid()}',
                         'world Wrong {alias root as selected}']:
            with self.subTest(consumer=consumer):
                self.rejected(root+consumer, 'E_WORLD_DEPENDENCY')

    def test_world_shared_inheritance_exposes_unqualified_members(self):
        self.accepted(CATALOGUE+'world Root {create Catalogue[Text] as data public shared inherit data type Key=identity[Items]} create Root as root')

    def test_world_inherits_module_members_with_its_selected_owner(self):
        self.accepted(CATALOGUE+'world Root inherits Catalogue[Text] as catalogue {type Key=identity[Items]} create Root as root build Server {world root}')
        self.accepted(CATALOGUE+'world Root[type Id]; specialize world Root[Text] inherits Catalogue[Text] as catalogue {type Key=identity[Items]} create Root[Text] as root')

    def test_shared_override_cannot_rebind_existing_member(self):
        self.rejected('module Base {public replaceable type Item=Text} '
                      'create Base as base module Child {public shared inherit base '
                      'public override type Item=Integer}', 'E_SHARED_OVERRIDE')

    def test_diamond_deduplicates_only_identical_bound_origins(self):
        self.accepted('module Base[type T] {public type Item=T} module Left inherits Base[Text] {} module Right inherits Base[Text] {} module Joined inherits Left,Right {type Selected=Item}')
        self.rejected('module Base[type T] {public type Item=T} module Left inherits Base[Text] {} module Right inherits Base[Integer] {} module Joined inherits Left,Right {type Selected=Item}', 'E_AMBIGUOUS')
        self.accepted(CATALOGUE+'create Catalogue[Text] as data module Joined {public shared inherit data as L public shared inherit data as R type Key=identity[Items]}')

    def test_nested_definition_is_not_a_component_parameter(self):
        self.rejected('module Outer {public module Inner {}} module Needs[component C] {} create Outer as outer create Needs[outer.Inner] as wrong', 'E_ARGUMENT_KIND')

    def test_foreign_target_is_symbolic_until_creation_and_then_selected(self):
        source = CATALOGUE+'\n module Consumer[component C:Catalogue[Text].Surface] {\n  public record Row {owner:identity[C.Items]}\n }\n world Root {create Catalogue[Text] as data create Consumer[data] as consumer}\n create Root as root'
        self.accepted(source)
        self.rejected(CATALOGUE+'\n module Consumer[module Definition] {public record Row {owner:identity[Definition.Items]}}\n world Root {create Consumer[Catalogue[Text]] as consumer}\n create Root as root', 'E_OWNER_REQUIRED')

    def test_uncreated_nested_outer_owner_prevents_world_completion(self):
        self.rejected('module Outer {\n public record Row {id:Text} public resource Items of Row {identity(id) supplied}\n public module Child {public type Key=identity[Items]}\n }\n world Root {create Outer.Child as child} create Root as root', 'E_OWNER_REQUIRED')

    def test_recursive_definition_can_terminate_through_specialization(self):
        self.accepted('module Chain[type T]; specialize[type T] module Chain[list[T]] {create Chain[T] as tail} specialize module Chain[Text] {} create Chain[list[list[Text]]] as root')

    def test_forward_acyclic_bindings_are_not_declaration_order_execution(self):
        self.accepted('module Provider {} module Consumer[component P] {} world Root {create Consumer[provider] as consumer create Provider as provider} create Root as root')

    def test_private_member_cannot_satisfy_public_component_contract(self):
        self.rejected('module Contract {public type Id=Text} module Hidden {private type Id=Text} module Need[component C:Contract.Surface] {} create Hidden as hidden create Need[hidden] as wrong', 'E_CONSTRAINT')

    def test_bound_world_rejects_unresolved_specialization(self):
        self.rejected('module Store[type Backend]; world Root {create Store[Text] as data} create Root as root', 'E_NO_SPECIALIZATION')

    def test_existing_component_dependencies_are_checked_at_world_completion(self):
        self.rejected(CATALOGUE+'\n module Unsafe {public type Key=identity[Catalogue[Text].Items]}\n create Unsafe as unsafe\n world Root[component Supplied] {}\n create Root[unsafe] as root', 'E_OWNER_REQUIRED')

    def test_unused_nested_definition_does_not_own_a_population(self):
        self.accepted(CATALOGUE+'\n world Root {public module Unused[component C] {public type Key=identity[C.Items]}}\n create Root as root')

    def test_component_contract_checks_callable_parameter_result_and_throws(self):
        requirement = 'module Contract {\n public signature Hooks {function convert(value:Text):Integer throws Text}\n }\n module Need[component C:Contract.Surface] {}\n '
        for signature in ['function convert(value:Integer):Integer throws Text',
                          'function convert(value:Text):Text throws Text',
                          'function convert(value:Text):Integer throws Integer']:
            with self.subTest(signature=signature):
                self.rejected(requirement+'module Provider {public signature Hooks {'+
                              signature+'}} create Provider as provider create Need[provider] as needs', 'E_CONSTRAINT')
        self.accepted(requirement+'create Contract as provider create Need[provider] as needs')

    def test_forwarded_public_formal_preserves_nominal_intent(self):
        self.rejected('module Types {public intent Id=Text public intent Different=Text} module Contract[public type Id:Types.Id] {} module Provider[public type Id] {} module Need[component C:Contract.Surface] {} create Provider[Types.Different] as provider create Need[provider] as needs', 'E_CONSTRAINT')

    def test_closed_world_rejects_uncreated_inner_resource_target(self):
        self.rejected('module Outer {public module Inner {\n public record Row {id:Text} public resource Items of Row {identity(id) supplied}\n }}\n world Root {create Outer as outer public type Key=identity[outer.Inner.Items]}\n create Root as root', 'E_OWNER_REQUIRED')
