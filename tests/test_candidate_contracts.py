"""Observable outcomes of synthetic candidate, signature and creation fixtures.

Run complete language checks. Standalone Python passes can stop before body
checking or omit later binding phases. Keep their own contracts in legacy.
"""
import re
import unittest
from pathlib import Path

from garns.constant_types import BooleanValue
from garns.parser import parse_document
from garns.resolved_graph import from_documents

import test_frontend
from test_candidate_carryover import CASES


class CandidateContracts(unittest.TestCase):
    resolve = test_frontend.FrontendTests.resolve

    def fixture(self, number):
        # The same one-based case numbers as CandidateCarryoverTests.
        case = CASES[number - 1]
        self.assertEqual(case['origin'].split('.')[-1], self._testMethodName.replace('test_outcome_for_', 'test_', 1))
        return case['source']

    def accepted(self, source):
        _, result = self.resolve(source)
        self.assertTrue(result['passed'], (source, result['diagnostics']))
        self.assertEqual(result['diagnostics'], [])
        return result['template_applications']

    def rejects(self, source, *codes):
        _, result = self.resolve(source)
        self.assertFalse(result['passed'], source)
        self.assertEqual({d['code'] for d in result['diagnostics']},
                         {'E_' + code for code in codes}, source)
        for diagnostic in result['diagnostics']:
            self.assertEqual(diagnostic['file'], '/virtual/test.garns')
            self.assertGreater(diagnostic['line'], 0)
            self.assertGreater(diagnostic['column'], 0)

    def selects(self, source, family, *origins, concrete=None):
        """Zero means primary. Positive indices identify authored specializations."""
        applications = [a for a in self.accepted(source) if a['family']['name'] == family]
        self.assertTrue(applications, source)
        starts = [m.start() for m in re.finditer(r'\bspecialize\b', source)]
        def position(start):
            prefix = source[:start]
            return prefix.count('\n') + 1, len(prefix.split('\n')[-1]) + 1
        def site(symbol):
            return symbol['line'], symbol['column']
        expected = {site(applications[0]['family']) if i == 0 else position(starts[i-1])
                    for i in origins}
        self.assertEqual({site(a['selected']) for a in applications}, expected, source)
        if concrete is not None:
            self.assertCountEqual(
                [(tuple(a['result']['path']), site(a['selected'])) for a in applications
                 if a['result']['path']],
                [(path, site(applications[0]['family']) if i == 0 else position(starts[i-1]))
                 for path, i in concrete.items()],
            )
        return applications

    def selected_world(self, source):
        path = Path('captures.garns').resolve()
        document = parse_document(source + ' create App as app build mainBuild {world app}', str(path))
        return from_documents({path: document}, path).world('App')

    def test_outcome_for_owned_record_types_preserve_component_identity(self):
        module, creations = self.fixture(178).split(' create ', 1)
        world = self.selected_world(module + ' world App {public create ' +
                                    creations.replace(' create ', ' public create ') + '}')
        types = [world.find((owner, 'Link', 'row')).declared_type for owner in ('a', 'b')]
        self.assertNotEqual(types[0].identity, types[1].identity)
        self.assertEqual([t.path for t in types], [('app', 'a', 'Row'), ('app', 'b', 'Row')])

    def test_outcome_for_imports_exports_and_anonymous_rules_do_not_lift_reference_names(self):
        source = self.fixture(153)
        sources = {'test.garns': source, 'other.garns': 'export module X {}'}
        self.accepted(sources)
        sources['test.garns'] = source[:-1] + ' type Bad=id}'
        self.rejects(sources, 'NAME')

    def analyze(self, source):
        resolver, _ = self.resolve(source)
        return resolver.analyze('/virtual/test.garns')

    def assert_primary(self, report, name):
        choices = [a for a in report['template_applications'] if a['family']['name'] == name]
        self.assertTrue(choices)
        for choice in choices:
            self.assertEqual(choice['selected']['id'], choice['family']['id'])

    def test_d1_wrapper_parity_for_needed_hard_boundary_classes(self):
        scenarios = (
            ('alias Bad=1+"x";', 'supports(Bad)', 'E_CONSTANT_OPERAND_TYPE'),
            ('module Inner[type T]; specialize module Inner[Integer] requires evaluate(true) {} specialize module Inner[Integer] requires evaluate(1 < 2) {}',
             'supports(Inner[T])', 'E_SPECIALIZATION_AMBIGUOUS'),
            ('module Broken[type T] {public type Item=T.Missing}',
             'supports(Broken[T])', 'E_MEMBER'))
        for definitions, atomic, expected in scenarios:
            for wrapper in ('direct', 'named', 'alias'):
                condition = atomic if wrapper == 'direct' else 'evaluate('+('Named' if wrapper == 'named' else 'Alias')+'[T])'
                source = (definitions+' concept Named[type T] = '+atomic+' alias Alias[type T] = Named[T]; module F[type T] {} specialize[type T] module F[T] requires '+condition+' {} world App {public create F[Integer] as x} create App as app build mainBuild {world app}')
                with self.subTest(expected=expected, wrapper=wrapper):
                    report = self.analyze(source)
                    self.assertIn(expected, {d['code'] for d in report['diagnostics']})

    def test_deduced_candidate_defaults_validate_independent_later_defaults(self):
        for defaults, expected in (
                ('type X=M.Missing,type U=Unknown', 'E_NAME'),
                ('type U=Unknown,type X=M.Missing', 'E_NAME'),
                ('type X=M.Missing,value V:X=1+"x"', 'E_CONSTANT_OPERAND_TYPE')):
            source = ('module Empty {} module F[module M] {} specialize[module M,'+defaults+'] module F[M] requires evaluate(true) {} world App {public create F[Empty] as x} create App as app build mainBuild {world app}')
            with self.subTest(defaults=defaults):
                report = self.analyze(source)
                self.assertIn(expected, {d['code'] for d in report['diagnostics']})
        source = ('module Empty {} module F[module M] {} specialize[module M,type X=M.Missing,type U=Integer] module F[M] requires evaluate(true) {} world App {public create F[Empty] as x} create App as app build mainBuild {world app}')
        report = self.analyze(source)
        self.assertEqual(report['diagnostics'], [])
        self.assert_primary(report, "F")

    def test_needed_callable_signature_errors_precede_dependent_call_rejection(self):
        cases = (
            ('public predicate check(x:Integer,y:Unknown)=true', '"wrong",1'),
            ('public predicate check(x:Integer,y:Unknown)=true', 'x="wrong",y=1'),
            ('public predicate check(x:Integer,y:Unknown)=true', 'y=1,x="wrong"'),
            ('public predicate check(x:Integer,y:Unknown)=true', 'wrong=1'),
            ('public predicate check(x:Integer,y:Unknown)=true', ''),
            ('requires pure function check(x:Integer):Unknown', '"wrong"'),
            ('requires pure function check(x:Integer):Unknown', 'wrong=1'),
            ('requires pure function check(x:Integer):Unknown', ''))
        for declaration, arguments in cases:
            source = ('module P {'+declaration+'} module Consumer[module M] {} specialize[module M] module Consumer[M] requires supports(M.check('+arguments+')) {} world App {public create Consumer[P] as c} create App as app build mainBuild {world app}')
            with self.subTest(declaration=declaration, arguments=arguments):
                report = self.analyze(source)
                self.assertEqual({d['code'] for d in report['diagnostics']}, {'E_NAME'})
                self.assertTrue(all('Unknown' in d['message'] for d in report['diagnostics']))
                self.assertTrue(all(d['line'] > 0 and d['column'] > 0 for d in report['diagnostics']))

    def test_signature_dependent_type_failure_does_not_hide_later_independent_error(self):
        for declaration, arguments, expected in (
                ('public predicate check(x:Q.Missing,y:Unknown)=true', '1,1', 'E_NAME'),
                ('public predicate check(y:Unknown,x:Q.Missing)=true', 'y=1,x=1', 'E_NAME'),
                ('requires pure function check(x:Q.Missing):Unknown', '1', 'E_NAME'),
                ('public predicate check(x:Q.Missing,y:Integer)=true', '1,1+"x"', 'E_CONSTANT_OPERAND_TYPE')):
            source = ('module Empty {} module P[module Q] {'+declaration+'} module Consumer[module M] {} specialize[module M] module Consumer[M] requires supports(M.check('+arguments+')) {} world App {public create Consumer[P[Empty]] as c} create App as app build mainBuild {world app}')
            with self.subTest(declaration=declaration, arguments=arguments):
                report = self.analyze(source)
                self.assertEqual({d['code'] for d in report['diagnostics']}, {expected})

    def test_valid_signature_mismatch_and_dependent_signature_lookup_still_fall_back(self):
        for provider, arguments in (
                ('module P {public predicate check(x:Integer,y:Text)=true}', '"wrong",1'),
                ('module P {public predicate check(x:Integer,y:Text)=true}', 'y=1,x="wrong"'),
                ('module P {public predicate check(x:Integer)=true}', 'wrong=1'),
                ('module P {public predicate check(x:Integer)=true}', ''),
                ('module Empty {} module Generic[module Q] {public predicate check(x:Q.Missing)=true} alias P=Generic[Empty];', '1')):
            source = (provider+' module Consumer[module M] {} specialize[module M] module Consumer[M] requires supports(M.check('+arguments+')) {} world App {public create Consumer[P] as c} create App as app build mainBuild {world app}')
            with self.subTest(provider=provider, arguments=arguments):
                report = self.analyze(source)
                self.assertEqual(report['diagnostics'], [])
                self.assert_primary(report, "Consumer")
        # An unrelated dependent receiver never lends permission to fixed-target arity.
        source = ('module P {public predicate check(x:Integer)=true} module Consumer[module M] {} specialize[module M] module Consumer[M] requires supports(P.check()) {} world App {public create Consumer[P] as c} create App as app build mainBuild {world app}')
        report = self.analyze(source)
        self.assertEqual({d['code'] for d in report['diagnostics']}, {'E_CONSTRAINT'})

    def test_outcome_for_concept_cycle_is_hard(self):
        self.rejects(self.fixture(1), 'CONCEPT_CYCLE')

    def test_outcome_for_dependent_member_wrong_boolean_type_rejects_specialization(self):
        self.selects(self.fixture(4), 'Consumer', 0)

    def test_outcome_for_identical_patterns_filter_before_ordering(self):
        self.selects(self.fixture(6), 'M', 1)
        self.rejects(self.fixture(7), 'SPECIALIZATION_AMBIGUOUS')

    def test_outcome_for_missing_dependent_lookup_alone_retains_primary_fallback(self):
        self.selects(self.fixture(12), 'F', 0)

    def test_outcome_for_needed_nondependent_concept_typo_is_hard(self):
        self.rejects(self.fixture(17), 'NAME')

    def test_outcome_for_supports_dependent_mixed_kind_uses_active_probe_tokens(self):
        self.selects(self.fixture(24), 'F', 0)

    def test_outcome_for_supports_division_checks_validity_without_constant_computation(self):
        self.selects(self.fixture(26), 'F', 0)
        self.rejects(self.fixture(25), 'CONSTANT_UNSUPPORTED')

    def test_outcome_for_supports_independent_malformed_operands_are_hard(self):
        self.rejects(self.fixture(27), 'CONSTANT_OPERAND_TYPE')
        self.rejects(self.fixture(30), 'CONSTANT_OPERAND_TYPE')
        self.rejects(self.fixture(29), 'CONSTANT_OPERAND_TYPE')
        self.rejects(self.fixture(28), 'CONSTANT_OPERAND_TYPE')

    def test_outcome_for_accessibility_and_short_circuit_guarded_member_use(self):
        self.selects(self.fixture(34), 'F', 1)
        self.selects(self.fixture(33), 'F', 0)
        self.selects(self.fixture(35), 'F', 0)
        self.selects(self.fixture(36), 'F', 0)
        self.selects(self.fixture(32), 'F', 0)

    def test_outcome_for_application_arguments_finish_independent_validation_after_rejection(self):
        self.rejects(self.fixture(39), 'NAME')
        self.rejects(self.fixture(41), 'NAME')
        self.rejects(self.fixture(38), 'ARITY', 'NAME')
        self.rejects(self.fixture(40), 'ARITY', 'NAME')
        self.rejects(self.fixture(37), 'NAME')

    def test_outcome_for_arity_failure_depends_on_receiver_signature_not_argument_contents(self):
        self.rejects(self.fixture(44), 'ARITY', 'ARGUMENT_KIND')
        self.rejects(self.fixture(46), 'ARITY', 'ARGUMENT_KIND')
        self.rejects(self.fixture(45), 'ARITY', 'ARGUMENT_KIND')
        self.selects(self.fixture(43), 'F', 0)
        self.selects(self.fixture(42), 'F', 1)

    def test_outcome_for_builtin_formation_uses_shared_sibling_validation(self):
        self.rejects(self.fixture(47), 'ARITY', 'NAME')
        self.rejects(self.fixture(49), 'ARGUMENT_KIND')
        self.rejects(self.fixture(48), 'ARGUMENT_KIND')

    def test_outcome_for_call_independent_invalid_argument_stays_hard(self):
        self.rejects(self.fixture(50), 'CONSTANT_OPERAND_TYPE')

    def test_outcome_for_canonical_matching_patterns_with_distinct_guards_remain_eligible(self):
        self.selects(self.fixture(53), 'F', 1)

    def test_outcome_for_changing_argument_concept_recursion_is_bounded(self):
        self.rejects(self.fixture(54), 'CONCEPT_LIMIT')

    def test_outcome_for_closed_full_duplicates_use_canonical_argument_identity(self):
        self.rejects(self.fixture(56), 'DUPLICATE_SPECIALIZATION')
        self.rejects(self.fixture(55), 'DUPLICATE_SPECIALIZATION')

    def test_outcome_for_direct_named_and_alias_wrappers_preserve_hard_failures(self):
        self.rejects(self.fixture(71), 'NAME')
        self.rejects(self.fixture(69), 'NAME')
        self.rejects(self.fixture(70), 'NAME')
        self.rejects(self.fixture(74), 'SPECIALIZATION_AMBIGUOUS')
        self.rejects(self.fixture(72), 'SPECIALIZATION_AMBIGUOUS')
        self.rejects(self.fixture(73), 'SPECIALIZATION_AMBIGUOUS')
        self.rejects(self.fixture(66), 'CONSTANT_OPERAND_TYPE')
        self.rejects(self.fixture(67), 'CONSTANT_OPERAND_TYPE')
        self.rejects(self.fixture(68), 'CONSTANT_OPERAND_TYPE')

    def test_outcome_for_guarded_duplicate_definitions_rejected_without_family_use(self):
        self.rejects(self.fixture(76), 'DUPLICATE_SPECIALIZATION')
        self.rejects(self.fixture(75), 'DUPLICATE_SPECIALIZATION')

    def test_outcome_for_indirect_concept_cycle_stays_hard(self):
        self.rejects(self.fixture(77), 'CONCEPT_CYCLE')

    def test_needed_complete_callable_signature_stays_hard_before_call_mismatch(self):
        for signature, arguments in (
            ('public predicate check(x:Integer,y:Unknown)=true', '"x",1'),
            ('public predicate check(x:Integer,y:Unknown)=true', 'y=1,x="x"'),
            ('public predicate check(x:Integer,y:Unknown)=true', 'wrong=1,x="x"'),
            ('public predicate check(x:Integer,y:Unknown)=true', ''),
            ('public predicate check(x:Integer,y:Unknown)=true', '"x",1,2'),
            ('requires pure function check(x:Integer):Unknown', '"x"'),
            ('requires pure function check(x:Integer):Unknown', 'wrong="x"'),
            ('requires pure function check(x:Integer):Unknown', '')):
            with self.subTest(signature=signature, arguments=arguments):
                source = ('module P {'+signature+'} module F[module M] {} specialize[module M] module F[M] requires supports(M.check('+arguments+')) {} create F[P] as x')
                self.rejects(source, 'NAME')
                self.assertTrue(all('Unknown' in d['message']
                                    for d in self.resolve(source)[1]['diagnostics']))

    def test_outcome_for_probes_do_not_allocate_components_or_leak_nested_rejections(self):
        self.selects(self.fixture(93), 'F', 0)

    def test_receiver_evidence_does_not_soften_independent_signature_type(self):
        self.rejects(
            'module Known {} module P {public predicate check(x:Known.Missing)=true} module F[module M] {} '
            'specialize[module M] module F[M] requires supports(M.check("x")) {} create F[P] as x',
            'MEMBER')
        self.rejects(
            'module Known {} module P {public predicate check(x:Known.Missing)=true} module F[module M] {} '
            'specialize[module M] module F[M] requires supports(M.check("x")) {} create F[P] as x',
            'MEMBER')

    def test_outcome_for_recovered_formal_keeps_later_expected_type_validation_hard(self):
        self.rejects(self.fixture(95), 'CONSTANT_OPERAND_TYPE')

    def test_outcome_for_registration_defers_component_dependent_full_pattern_identity(self):
        self.selects(self.fixture(96), 'Choose', 1)

    def test_outcome_for_registration_forms_closed_actuals_without_target_selection_or_effects(self):
        self.selects(self.fixture(97), 'Unrelated', 0)

    def test_outcome_for_rejected_outer_probe_does_not_publish_inner_application_references(self):
        self.selects(self.fixture(98), 'F', 0)

    def test_outcome_for_selected_schema_body_failure_and_nested_ambiguity_are_hard(self):
        self.rejects(self.fixture(100), 'NAME')
        self.rejects(self.fixture(101), 'SPECIALIZATION_AMBIGUOUS')

    def test_outcome_for_signature_type_formation_checks_independent_later_types(self):
        self.rejects(self.fixture(103), 'NAME')
        self.rejects(self.fixture(104), 'NAME')
        self.selects(self.fixture(102), 'F', 0)

    def test_outcome_for_specialization_defaults_finish_independent_validation(self):
        self.rejects(self.fixture(106), 'NAME')
        self.selects(self.fixture(105), 'F', 0)

    def test_outcome_for_specialization_patterns_do_not_hide_independent_errors(self):
        self.rejects(self.fixture(109), 'NAME')
        self.rejects(self.fixture(107), 'NAME')
        self.selects(self.fixture(108), 'F', 0)

    def test_outcome_for_true_or_skips_wrapper_but_does_not_hide_needed_invalid_alias(self):
        self.rejects(self.fixture(123), 'CONSTANT_OPERAND_TYPE')
        self.rejects(self.fixture(124), 'CONSTANT_OPERAND_TYPE')
        self.rejects(self.fixture(125), 'CONSTANT_OPERAND_TYPE')

    def test_valid_callable_signature_wrong_argument_still_falls_back(self):
        self.selects(
            'module P {public predicate check(x:Integer,y:Integer)=true} module F[module M] {record Fallback '
            '{id:Integer}} specialize[module M] module F[M] requires supports(M.check("x",1)) {} create F[P] '
            'as x',
            'F', 0)
        self.selects(
            'module P {public predicate check(x:Integer,y:Integer)=true} module F[module M] {record Fallback '
            '{id:Integer}} specialize[module M] module F[M] requires supports(M.check(y=1,x="x")) {} create '
            'F[P] as x',
            'F', 0)
        self.selects(
            'module P {requires pure function check(x:Integer):Boolean} module F[module M] {record Fallback '
            '{id:Integer}} specialize[module M] module F[M] requires supports(M.check("x")) {} create F[P] as'
            ' x',
            'F', 0)

    def test_outcome_for_same_source_creation_under_two_parents_does_not_mix_candidates(self):
        self.rejects(self.fixture(127), 'NO_SPECIALIZATION')

    def test_outcome_for_successful_fallback_does_not_report_rejected_candidate_as_error(self):
        self.selects(self.fixture(128), 'Choose', 0)

    def test_outcome_for_alias_definition_failure_is_outside_immediate_context(self):
        self.rejects(self.fixture(129), 'NAME')

    def test_outcome_for_bound_module_parameter_supports_dependent_public_member(self):
        self.selects(self.fixture(130), 'Choose', 1)

    def test_outcome_for_discarded_deep_lookup_does_not_publish_usage(self):
        self.selects(self.fixture(131), 'Choose', 0)

    def test_outcome_for_equivalent_dependent_paths_allow_ordering_by_other_arguments(self):
        self.selects(self.fixture(132), 'Choose', 2)

    def test_outcome_for_existing_public_parameter_selects_candidate_without_an_alias(self):
        self.selects(self.fixture(133), 'Choose', 1)

    def test_outcome_for_member_on_non_scope_and_wrong_member_category_reject_candidates(self):
        self.selects(self.fixture(134), 'Choose', 0)
        self.selects(self.fixture(135), 'Choose', 0)

    def test_outcome_for_missing_dependent_member_rejects_candidate_and_primary_is_used(self):
        self.selects(self.fixture(136), 'Choose', 0)

    def test_outcome_for_non_dependent_typo_is_hard(self):
        self.rejects(self.fixture(138), 'NAME')

    def test_outcome_for_only_winning_candidate_publishes_reference_effects(self):
        self.selects(self.fixture(140), 'Choose', 2)
        self.selects(self.fixture(139), 'Choose', 1)

    def test_outcome_for_private_parameter_rejects_candidate_instead_of_the_creation(self):
        self.selects(self.fixture(141), 'Choose', 0)

    def test_outcome_for_probe_cannot_allocate_a_not_yet_created_constant_component(self):
        self.selects(self.fixture(142), 'Choose', 1)

    def test_outcome_for_public_parameter_visibility_also_applies_outside_sfinae(self):
        self.selects(self.fixture(143), 'Consumer', 0)
        self.rejects(self.fixture(144), 'VISIBILITY')

    def test_outcome_for_public_primary_parameter_survives_partial_specialization(self):
        self.selects(self.fixture(145), 'Provider', 1)

    def test_outcome_for_selected_body_failure_is_hard_and_does_not_fall_back(self):
        self.rejects(self.fixture(146), 'NAME')

    def test_outcome_for_undeducible_parameter_is_recorded_as_candidate_rejection(self):
        self.rejects(self.fixture(147), 'UNBOUND_SPECIALIZATION_PARAMETER')

    def test_outcome_for_unknown_requested_name_is_still_hard_outside_substitution(self):
        self.rejects(self.fixture(148), 'MEMBER')

    def test_outcome_for_unsupported_candidate_syntax_is_not_silently_discarded(self):
        self.selects(self.fixture(149), 'Choose', 0)

    def test_outcome_for_valid_but_losing_candidate_does_not_publish_usage(self):
        self.rejects(self.fixture(150), 'SPECIALIZATION_AMBIGUOUS')

    def test_dependent_value_pattern_failure_direct_and_through_alias(self):
        self.rejects(
            'alias Label[value V:Integer] = V+"_x"; alias Choose[value V:Integer,value W:Integer] = V; '
            'specialize[value V:Integer] alias Choose[V,V+"_x"] = V; module Consumer[value N:Integer] {} '
            'export create Consumer[Choose[1,2]] as x',
            'CONSTANT_OPERAND_TYPE')
        self.rejects(
            'alias Label[value V:Integer] = V+"_x"; alias Choose[value V:Integer,value W:Integer] = V; '
            'specialize[value V:Integer] alias Choose[V,Label[V]] = V; module Consumer[value N:Integer] {} '
            'export create Consumer[Choose[1,2]] as x',
            'CONSTANT_OPERAND_TYPE')

    def test_value_alias_specialization_operand_failure_uses_primary(self):
        self.rejects(
            'alias Choose[value V:Integer] = V; specialize[value V:Integer] alias Choose[V] = V+"_x" module '
            'Consumer[value N:Integer] {} export create Consumer[Choose[1]] as x',
            'CONSTANT_OPERAND_TYPE')

    def test_outcome_for_duplicate_diagnostics_preserve_both_locations_and_continue(self):
        self.rejects(self.fixture(151), 'DUPLICATE')

    def test_outcome_for_duplicate_formals_report_instead_of_crashing_collection(self):
        self.rejects(self.fixture(152), 'DUPLICATE')

    def test_outcome_for_module_kinds_and_exported_creation_are_preserved(self):
        self.selects(self.fixture(154), 'Root', 0)

    def test_outcome_for_nested_scopes_forward_references_order_and_source_locations(self):
        self.accepted(self.fixture(155))

    def test_outcome_for_specializations_are_collected_without_unsafe_syntactic_cache_keys(self):
        self.accepted(self.fixture(156))

    def test_outcome_for_visibility_modifiers_and_template_parameter_kinds_are_enums(self):
        self.accepted(self.fixture(157))

    def test_outcome_for_alias_cycle_and_forward_component_dependency_are_distinguished(self):
        self.rejects(self.fixture(158), 'ALIAS_CYCLE')
        self.selects(self.fixture(159), 'A', 0)

    def test_outcome_for_ambiguity_retains_both_declaration_origins(self):
        self.rejects(self.fixture(160), 'DUPLICATE_SPECIALIZATION')

    def test_outcome_for_circular_binding_is_not_a_grounded_reference_cycle(self):
        self.rejects(self.fixture(161), 'INSTANCE_CYCLE')

    def test_outcome_for_exact_and_partial_selection_and_no_inventory_for_unselected_body(self):
        self.selects(self.fixture(165), 'Box', 1, 2)

    def test_outcome_for_missing_extra_wrong_kind_unknown_names_and_unused_invalid_child(self):
        self.rejects(self.fixture(170), 'ARITY')
        self.rejects(self.fixture(167), 'ARITY')
        self.rejects(self.fixture(169), 'ARGUMENT_KIND')
        self.rejects(self.fixture(168), 'NAME')
        self.rejects(self.fixture(166), 'NAME')
        self.rejects(self.fixture(171), 'ARITY')

    def test_outcome_for_module_is_not_a_field_type_or_container_element_type(self):
        self.rejects(self.fixture(173), 'TYPE')
        self.rejects(self.fixture(174), 'ARGUMENT_KIND')

    def test_outcome_for_owned_cycle_and_argument_changing_expansion_are_bounded(self):
        self.rejects(self.fixture(176), 'INSTANCE_CYCLE')
        self.rejects(self.fixture(177), 'LIMIT')

    def test_outcome_for_partial_order_prefers_exact_over_partial_and_repeated_variables_unify(self):
        self.selects(self.fixture(180), 'A', 2)
        self.selects(self.fixture(179), 'A', 0, 1,
                     concrete={('different',): 0, ('same',): 1})

    def test_outcome_for_qualified_private_type_is_rejected_even_in_same_source_file(self):
        self.rejects(self.fixture(181), 'VISIBILITY')

    def test_outcome_for_qualified_record_references_allow_finite_mutual_reference_graph(self):
        self.selects(self.fixture(182), 'A', 0)

    def test_outcome_for_successfully_terminating_argument_dependent_recursion(self):
        self.selects(self.fixture(183), 'A', 0, 1,
                     concrete={('app',): 0, ('app', 'child'): 1})

    def test_outcome_for_unsupported_forms_are_errors_not_successful_silent_gaps(self):
        self.selects(self.fixture(185), 'A', 0)

    def test_outcome_for_unused_module_family_still_checks_declared_parameter_kinds(self):
        self.rejects(self.fixture(186), 'FAMILY_SIGNATURE')

    def test_named_arguments_and_callable_aliases(self):
        # Isolate binding from the intentionally invalid predicate body in the
        # standalone Python probe. The complete compiler checks both.
        for alias in ('', 'alias Forward[module M] = M.check;'):
            call = '(Forward[M])' if alias else 'M.check'
            for args in ('1,"ok"', 'y="ok",x=1', '1,y="ok"', '"x",1', 'x=1,z="x"',
                         'x=1,x=2', 'x=1', '1,x=2', 'x=1,2', '1,"ok",3'):
                valid = args in ('1,"ok"', 'y="ok",x=1', '1,y="ok"')
                for body in ('true', 'Unknown'):
                    with self.subTest(call=call, args=args, body=body):
                        source = (f'module P {{public predicate check(x:Integer,y:Text)={body}}} '
                                  f'{alias} module F[module M] requires supports({call}({args})) '
                                  '{} create F[P] as x')
                        errors = []
                        if body == 'Unknown':
                            errors.append('NAME')
                        if not valid:
                            errors.append('TEMPLATE_REQUIREMENT')
                        if errors:
                            self.rejects(source, *errors)
                        else:
                            self.selects(source, 'F', 0)

    def test_dependent_signature_mismatch_only_discards_the_specialization(self):
        for arg, winner in [('1', 1), ('"x"', 0)]:
            self.selects('module P {public predicate check(x:Integer)=true} '
                         'module F[module M] {} specialize[module M] module F[M] '
                         'requires supports(M.check('+arg+')) {} create F[P] as x', 'F', winner)

    def test_capture_rechecked_at_concrete_use(self):
        declaration = ('module Provider {public type Key=Integer} module Missing {} '
                       'module Outer[module M] {public module Inner requires supports(M.Key) {}}')
        self.assertTrue(self.resolve(declaration)[1]['dependent_obligations'])
        self.selects(declaration+' create Outer[Provider] as parent create parent.Inner as child',
                     'Inner', 0)
        self.rejects(declaration+' create Outer[Missing] as parent create parent.Inner as child',
                     'TEMPLATE_REQUIREMENT')

    def test_canonical_value_and_per_use_origins(self):
        apps = self.selects('concept C[value N:Integer] = evaluate(N>0) '
                            'module M {public alias A=C[2];\n public alias B=C[1+1];} '
                            'create M as x', 'C', 0)
        self.assertCountEqual([a['line'] for a in apps], [1, 2])
        self.assertEqual(len({a['result']['reference_id'] for a in apps}), 1)

    def test_receiver_capture_is_part_of_identity(self):
        modules = ('module Box[value N:Integer] {} module Outer[value N:Integer] {'
                   'public concept Positive = evaluate(N>0) public alias result=Positive; '
                   'public alias A=Box[1+1]; public alias B=Box[2];} ')
        apps = self.accepted(modules + 'create Outer[1] as positive create Outer[-1] as negative')
        world = self.selected_world(modules + 'world App {public create Outer[1] as positive '
                                    'public create Outer[-1] as negative}')
        self.assertEqual([world.find((owner, 'result')).alias_target.constant_value
                          for owner in ('positive', 'negative')], [BooleanValue(True), BooleanValue(False)])
        boxes = [a['result']['reference_id'] for a in apps if a['family']['name'] == 'Box']
        self.assertEqual(len(boxes), 2)
        self.assertEqual(boxes[0], boxes[1])
        captures = {tuple(a['result']['path']): a['result']['reference_id'] for a in apps
                    if a['family']['name'] == 'Positive' and len(a['result']['path']) == 2}
        self.assertEqual(set(captures), {('positive', 'Positive'), ('negative', 'Positive')})
        self.assertEqual(len(set(captures.values())), 2)

    def test_formation_checks_every_operand_even_when_not_evaluated(self):
        for expr in ('1 / 0', '1 % 0', '-1 * 2 + 3 - 4', '9' * 5000, '"a" + "b"',
                     'not false', 'true and false', 'false or true', '(1 < 2) and ("a" != "b")',
                     '[1,2]', '[[true],[false]]', '[]', 'true or (1 / 0 > 0)'):
            with self.subTest(expr=expr[:28]):
                self.selects('module F[type T] requires supports('+expr+') {} '
                             'create F[Text] as x', 'F', 0)
        for expr in ('true + false', '"a" / "b"', '[1, "a"]', 'true or 1', 'false and 1'):
            with self.subTest(expr=expr):
                self.rejects('module F[type T] requires supports('+expr+') {} '
                             'create F[Text] as x', 'CONSTANT_OPERAND_TYPE')

    def test_non_template_guarded_members(self):
        for member in ('type Item REQ =Integer', 'concept Item REQ =evaluate(true)',
                       'record Item REQ {id:Integer}', 'intent Item REQ :Integer',
                       'trait Item REQ {id:Integer}', 'value Item REQ =Integer',
                       'alias Item REQ =Integer;'):
            for enabled in ('true', 'false'):
                with self.subTest(member=member, enabled=enabled):
                    body = member.replace('REQ', 'requires evaluate('+enabled+')')
                    source = 'module M {public '+body+' public alias Selected=Item;} create M as x'
                    if enabled == 'true':
                        self.selects(source, 'M', 0)
                    else:
                        self.rejects(source, 'TEMPLATE_REQUIREMENT')

    def test_dependent_operands_fall_back_only_after_binding(self):
        for operand in ('M.enabled+"x"', 'not M.enabled', 'M.enabled and true',
                        'M.enabled<"x"', '[[M.enabled],["x"]]'):
            with self.subTest(operand=operand):
                self.selects('module P {public alias enabled=(1);} module F[module M] {} '
                             'specialize[module M] module F[M] requires supports('+operand+') {} '
                             'export create F[P] as x', 'F', 0)

    def test_nested_list_pending_elements_refine_in_both_orders(self):
        for literal in ('1', '"s"'):
            for operand in ('[[M.enabled],['+literal+']]', '[['+literal+'],[M.enabled]]'):
                with self.subTest(operand=operand):
                    generic = 'module F[module M] requires supports('+operand+') {} '
                    self.assertTrue(self.resolve(generic)[1]['dependent_obligations'])
                    self.selects('module P {public alias enabled=('+literal+');} '+generic+
                                 'export create F[P] as x', 'F', 0)

    def test_distinct_outer_creations_have_distinct_nested_bindings(self):
        cases = [
            ('module A[type T] {record Row {id:T}} module B[module Definition] '
             '{create Definition as copy} create A[Text] as original create B[original] as consumer',
             {'original', 'consumer.copy'}),
            ('module A[type T] {record Row {id:T}} module B[module Maker[type T]] '
             '{create Maker[Text] as left create Maker[Text] as right} create B[A] as app',
             {'app.left', 'app.right'}),
            ('module A[type T] {record Row {id:T}} module B[type T] {create A[T] as left '
             'create A[T] as right} export create B[Text] as east export create B[Text] as west',
             {'east.left', 'east.right', 'west.left', 'west.right'}),
        ]
        for source, paths in cases:
            with self.subTest(paths=paths):
                applied = [a for a in self.accepted(source)
                           if a['family']['name'] == 'A' and a['result']['path']]
                self.assertCountEqual(['.'.join(a['result']['path']) for a in applied], paths)
                self.assertEqual(len({a['result']['reference_id'] for a in applied}), len(paths))
                for a in applied:
                    binding, = a['bindings']
                    self.assertEqual(binding['selection']['name'], 'Text')

    def test_default_binding_keeps_preceding_argument_origin(self):
        app, = self.selects('module A[type T, type U=T] {record Row {id:U}} '
                            'create A[Text] as app', 'A', 0)
        self.assertEqual([b['name'] for b in app['bindings']], ['T', 'U'])
        for binding in app['bindings']:
            selection = binding['selection']
            self.assertEqual(selection['name'], 'Text')
            self.assertEqual(selection['provenance'], [
                {'argument': 'argument A.T', 'file': '/virtual/test.garns', 'line': 1}])

    def test_member_access_locates_the_failing_use_and_the_declaring_scope(self):
        for source, site, related in [
            ('module M {public record R {x:Text} public predicate P(r:R)=r.typo}', 'r.typo', ['M','P']),
            ('module D {} module M[module X] {public type V=X.Missing} create M[D] as bad',
             '.Missing', ['M','V']),
        ]:
            with self.subTest(site=site):
                diagnostic, = self.resolve(source)[1]['diagnostics']
                self.assertEqual(diagnostic['code'], 'E_MEMBER')
                self.assertEqual(diagnostic['column'], source.index(site)+1)
                self.assertEqual([d['declaration'] for d in diagnostic['related']], related)

    def test_guards_require_explicit_modes_and_boolean_values(self):
        for guard in ('true', 'M.enabled', 'not false', 'evaluate(true) or false'):
            self.rejects('module F[type T] requires '+guard+' {} create F[Text] as x',
                         'CONSTANT_INVALID_VALUE')
        for value in ('1', '0', '"true"'):
            self.rejects('module F[type T] requires evaluate('+value+') {} create F[Text] as x',
                         'CONSTANT_OPERAND_TYPE')
        for guard in ('evaluate(false) and evaluate(missing)',
                      'all evaluate(true) requires evaluate(false)'):
            self.rejects('module F[type T] requires '+guard+' {} create F[Text] as x',
                         'TEMPLATE_REQUIREMENT')
        self.rejects('module F[type T] requires evaluate(true) requires evaluate(false) {}',
                     'TEMPLATE_REQUIREMENT')
        self.rejects('module F[type T] {} specialize module F[Text] requires all evaluate(true) {}',
                     'TEMPLATE_REQUIREMENT')

    def test_list_conflicts_survive_failed_member_lookup_in_any_position(self):
        from itertools import permutations
        for first, second in [('1', '"s"'), ('[1]', '["s"]')]:
            for args in permutations(('M.Missing', first, second)):
                with self.subTest(args=args):
                    source = ('module P {} module F[module M] {} specialize[module M] module F[M] '
                              'requires supports(['+','.join(args)+']) {} create F[P] as x')
                    self.rejects(source, 'CONSTANT_OPERAND_TYPE')
                    self.selects(source.replace(second, first), 'F', 0)

    def test_qualified_nested_application_kind_and_arity(self):
        for member in ('Inner', 'Make'):
            prefix = ('module A {public module Inner[type T] {} public alias Make[type T] = Inner[T];} '
                      'module F[module M] {} specialize[module M] module F[M] requires supports(M.')
            for args, winner in [('Integer', 1), ('Integer,Integer', 0)]:
                with self.subTest(member=member, args=args):
                    self.selects(prefix+member+'['+args+']) {} export create F[A] as x', 'F', winner)

    def test_module_alias_checks_its_requirement_at_instantiation(self):
        for access in ('x.Item', 'x.Selected'):
            declaration = ('module M {public module Item requires evaluate(false) {} '
                           'public alias Selected=Item;} create M as x')
            self.selects(declaration, 'M', 0)
            self.rejects(declaration+' create '+access+' as y', 'TEMPLATE_REQUIREMENT')

    def test_target_naming_adds_no_created_component(self):
        source = ('module Name[public value Name:Text] {} '
                     'module Data[value Label:Text] {public record Row {Id:Integer} '
                     'public resource Rows of Row target_name Name[Label] {identity(Id) supplied}} '
                     'export create Data["Legacy"] as selected')
        self.selects(source, 'Data', 0)
        for extra, expected in [('', [['selected']]),
                                (' create Name["other"] as other', [['selected'], ['other']])]:
            self.assertCountEqual([a['result']['path'] for a in self.accepted(source + extra)], expected)

    def test_filtering_precedes_pattern_specificity_in_both_directions(self):
        for full_flag, partial_flag, marker in [('false', 'true', 'specialize['),
                                               ('true', 'false', 'specialize module')]:
            source = ('module F[type T] {} specialize[type U] module F[list[U]] requires evaluate(' + partial_flag + ') {} specialize module F[list[Text]] requires evaluate(' + full_flag + ') {} export create F[list[Text]] as selected')
            with self.subTest(full=full_flag, partial=partial_flag):
                self.selects(source, 'F', 1 if partial_flag == "true" else 2)

    def test_exact_value_specializations_use_evaluated_identity_and_formal_context(self):
        cases = (
            ('value V:Text', '"\\u00e9"', '"e"+"\\u0301"', True, ''),
            ('value V:list[Integer]', '[1,2]', '[1,1+1]', True, ''),
            ('value V:list[Integer]', '[1,2]', '[2,1]', False, ''),
            ('value V:list[Integer]', '[]', '[]', True, ''),
            ('type T,value V:list[T]', 'U,[]', 'Integer,[]', True, '[type U]'),
            ('type T,value V:list[T]', 'U,[]', 'Text,[]', True, '[type U]'),
            ('type T,value V:list[T]', 'U,[]', 'Integer,[1]', False, '[type U]'),
        )
        for formals, pattern, actual, specializes, free in cases:
            source = (f'module F[{formals}] {{public type Marker=Text}} specialize{free} module F[{pattern}] {{public type Marker=Integer}} export create F[{actual}] as selected')
            with self.subTest(pattern=pattern, actual=actual):
                self.selects(source, 'F', int(specializes))

    def test_contextual_empty_patterns_order_full_before_partial_in_both_routes(self):
        for concrete in ('Integer', 'Text'):
            for typed, literal in (('list[T]', '[]'), ('list[T]', '([])'),
                                   ('list[list[T]]', '[[],[]]'), ('list[list[T]]', '([([]),([])])')):
                primary = f'module Types {{public intent Limit:Integer requires $>=0}} module F[type T,value V:{typed}] {{}} '
                partial = f'specialize[type U] module F[U,{literal}] {{}} '
                full = f'specialize module F[{concrete},{literal}] {{}} '
                for declarations in (partial+full, full+partial):
                    source = primary+declarations+f'export create F[{concrete},{literal}] as selected'
                    with self.subTest(concrete=concrete, literal=literal, declarations=declarations):
                        self.selects(source, 'F', 1 if declarations.startswith(full) else 2)

    def test_non_deduced_value_patterns_are_ordered_by_evaluated_identity(self):
        for formals, free, pattern, concrete, actual in (
            ('value A:Integer,value B:Integer', 'value N:Integer', 'N,N+1', '1,2', '1,1+1'),
            ('type T,value V:list[list[T]]', 'type U', 'U,[[],[1]]', 'Integer,[[],[1]]', 'Integer,[[],[1]]'),
            ('type T,value V:list[T]', 'type U', 'U,[One]', 'Integer,[1]', 'Integer,[1]'),
            ('type T,value V:T', 'type U', 'U,"a"+"b"', 'Text,"ab"', 'Text,"a"+"b"'),
        ):
            primary = f'alias One=1; module F[{formals}] {{}} '
            partial = f'specialize[{free}] module F[{pattern}] {{}} '
            full = f'specialize module F[{concrete}] {{}} '
            for definitions in (partial+full, full+partial):
                source = primary+definitions+f'export create F[{actual}] as selected'
                with self.subTest(pattern=pattern, definitions=definitions):
                    self.selects(source, 'F', 1 if definitions.startswith(full) else 2)

    def test_integer_and_string_constant_expressions(self):
        for typed, expression, expected in [('Integer', '1+2*3', 7), ('Text', '"crm"+"_sales"', 'crm_sales')]:
            with self.subTest(typed=typed):
                source = f'module M[value V:{typed}] {{}} export create M[{expression}] as x'
                app, = self.selects(source, 'M', 0)
                binding, = app['bindings']
                self.assertEqual(binding['name'], 'V')
                actual = binding['value']['constant']
                self.assertIs(type(actual), type(expected))
                self.assertEqual(actual, expected)

    def test_world_specialization_selects_from_public_settings(self):
        source = ('module Backends {public type Postgres=Text public type Mongo=Integer} '
                  'module Settings[public type Backend] {} module Store[type Backend,type Id]; '
                  'specialize[type Id] module Store[Backends.Postgres,Id] {public type Chosen=Text} '
                  'specialize[type Id] module Store[Backends.Mongo,Id] {public type Chosen=Integer} '
                  'world Root[module Config] {public create Store[Config.Backend,Text] as data} '
                  'create Root[Settings[Backends.Postgres]] as sql '
                  'create Root[Settings[Backends.Mongo]] as documents')
        choices = self.selects(source, 'Store', 1, 2)
        self.assertEqual({tuple(a['result']['path']): a['selected']['column'] for a in choices},
                         {('sql', 'data'): source.index('specialize') + 1,
                          ('documents', 'data'): source.rindex('specialize') + 1})

    def test_dependencies_include_actuals_and_not_member_or_argument_labels(self):
        guard = ('module Empty {} module F[module T] {} specialize[module T] module F[T] '
                 'requires supports({}) {} create F[Empty] as x')
        predicate = 'module Fixed {public predicate check(x:Integer)=true} '
        for definitions, operand, error in [
            ('module Fixed {} ', 'Fixed.T', 'MEMBER'),
            (predicate, 'Fixed.check(T=1)', 'CONSTRAINT'),
            (predicate, 'Fixed.check(T.n)', None),
            ('module Fixed[type A] {} ', 'Fixed[T.n]', None),
            ('module Fixed[type A] {} module Other {} ', 'Fixed[Other.T]', 'MEMBER'),
            ('', 'T.member', None),
        ]:
            with self.subTest(operand=operand):
                source = definitions+guard.replace('supports({})', 'supports('+operand+')')
                if error:
                    self.rejects(source, error)
                else:
                    self.selects(source, 'F', 0)
