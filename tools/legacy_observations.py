"""List evidence for the Phase 6 legacy baseline, without importing either compiler.

Pass the outputs of tools/run_tests.py legacy --list and unit --list, respectively.
A link identifies a comparison point, never equivalence of every assertion.
See observations.gyld.py for review scope and the remaining evidence gaps.
"""
import argparse
from collections import Counter, defaultdict
import json
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[1]
TESTS = ROOT / 'tests'
RESOLVER = ROOT / 'native/resolver/tests'
CANDIDATE = 'test_candidate_contracts.CandidateContracts.test_'
RECEIVER = 'test_native_observations.ReceiverEvidence.test_'
DIAGNOSTIC = 'test_native_diagnostic_evidence.NativeDiagnosticEvidence.test_'

# Pair related behavior even where the Python collaborator has no native analogue.
RELATED = {
    'representation_admission_does_not_claim_codec_proof':
        'test_representations.RepresentationTests.test_exact_carrier_and_proof_boundary',
    'call_binding': CANDIDATE+'named_arguments_and_callable_aliases',
    'concept_conditions': CANDIDATE+'guards_require_explicit_modes_and_boolean_values',
    'expression_probe': CANDIDATE+'formation_checks_every_operand_even_when_not_evaluated',
    'callable_entity_alias_preserves_signature_and_failure_classification':
        CANDIDATE+'named_arguments_and_callable_aliases',
    'static_predicate_calls_validate_signature_without_body':
        CANDIDATE+'named_arguments_and_callable_aliases',
    'dependent_wrong_signature_rejects_candidate':
        CANDIDATE+'dependent_signature_mismatch_only_discards_the_specialization',
    'nontemplate_guarded_member_reference_uses_common_admission':
        CANDIDATE+'non_template_guarded_members',
    'pending_capture_is_rechecked_after_concrete_binding':
        CANDIDATE+'capture_rechecked_at_concrete_use',
    'receiver_captures_and_canonical_alias_identity': CANDIDATE+'receiver_capture_is_part_of_identity',
    'repeated_concept_application_identity_keeps_use_origins':
        CANDIDATE+'canonical_value_and_per_use_origins',
    'd6_same_named_instances_keep_boolean_binding_and_method_receiver_edges':
        RECEIVER+'concept_values_retain_their_receiver',
    'inherited_read_keeps_selected_relation_instance_and_interned_refs':
        RECEIVER+'inherited_read_retains_selected_relation_instances',
    'joined_query_accepts_component_aliases_without_erasing_nominal_identity':
        RECEIVER+'assigned_actions_follow_their_own_aliased_relationships',
    'b2_b3_substituted_application_kinds_arity_and_entity_alias_parity':
        CANDIDATE+'qualified_nested_application_kind_and_arity',
    'nested_list_pending_types_refine_after_binding': CANDIDATE+'nested_list_pending_elements_refine_in_both_orders',
    'nested_list_dependent_mismatch_still_falls_back': CANDIDATE+'dependent_operands_fall_back_only_after_binding',
    'dependent_invalid_expression_falls_back': CANDIDATE+'dependent_operands_fall_back_only_after_binding',
    'reference_unknown_name_message': DIAGNOSTIC+'predicate_error_locates_unknown_operand',
    'reference_specialization_provenance': DIAGNOSTIC+'shared_invalid_specialization_reports_the_definition',
    'reference_unknown_member_message': CANDIDATE+'member_access_locates_the_failing_use_and_the_declaring_scope',
    'reference_member_provenance': CANDIDATE+'member_access_locates_the_failing_use_and_the_declaring_scope',
    'human_and_machine_reports_explain_every_rejected_candidate':
        DIAGNOSTIC+'both_failed_candidates_leave_the_family_unselected',
    'no_viable_candidate_preserves_all_rejection_reasons':
        DIAGNOSTIC+'both_failed_candidates_leave_the_family_unselected',
    'component_to_module_projection_keeps_arguments_but_creates_fresh_child':
        CANDIDATE+'distinct_outer_creations_have_distinct_nested_bindings',
    'module_family_parameter_creates_fresh_supplied_definitions':
        CANDIDATE+'distinct_outer_creations_have_distinct_nested_bindings',
    'default_uses_preceding_bound_formal': CANDIDATE+'default_binding_keeps_preceding_argument_origin',
    'candidate_resource_name_binding_retains_resource_semantics_limit':
        CANDIDATE+'target_naming_adds_no_created_component',
}
INSPECTION = {
    'bundle_forwarding_preserves_selected_catalogue_slot_and_bridge':
        'forwarding_a_bundle_preserves_all_three_target_identities',
    'projected_recreation_keeps_external_component_dependencies':
        'projection_recreates_owned_components_but_preserves_captured_targets',
    'alias_does_not_retarget_original_member_body': 'member_alias_does_not_retarget_a_sibling_body',
    'nested_outer_relation_keeps_outer_owner': 'aliases_and_nested_creations_retain_the_defining_owner',
    'shared_members_are_unqualified_and_identity_preserving':
        'aliases_and_nested_creations_retain_the_defining_owner',
    'public_component_and_module_parameters_have_distinct_identity':
        'aliases_and_nested_creations_retain_the_defining_owner',
    'two_parents_each_own_two_children': 'equal_arguments_do_not_merge_children_or_their_creation_paths',
    'two_parents_create_four_children_with_identical_arguments':
        'equal_arguments_do_not_merge_children_or_their_creation_paths',
    'nested_capture_alias_resolves_per_enclosing_creation':
        'captures_defaults_and_selected_bodies_preserve_concrete_fields',
    'exact_and_partial_selection_and_no_inventory_for_unselected_body':
        'captures_defaults_and_selected_bodies_preserve_concrete_fields',
}

# These suites also exercise APIs below the language boundary. Never infer
# equivalence from a related suite or from the absence of a Python analogue.
CONTEXT = {
    'argument_scheduling': 'candidate sibling validation and diagnostic ordering',
    'boolean_values': 'native/values/tests/evaluation.rs',
    'value_evaluator': 'native/values/tests/evaluation.rs',
    'native_expression_consumers': 'native/values/tests/evaluation.rs and expression formation',
    'module_freezing': 'consumer_inspection.rs and Python freeze contracts',
    'module_structures': 'consumer_inspection.rs and Python object model',
    'instantiation_context': 'tests/test_references.py and Python accounting',
}
PRIVATE = {
    'ordinary_definitions_skip_identity_walk_when_no_inherited_views_exist',
    'rejects_nonpositioned_input_instead_of_inventing_locations',
    'nested_cache_rollback_preserves_container_identity',
    'probe_return_contract_is_strict',
    'shared_core_is_called_by_both_consumers',
    'shared_pattern_and_ordering_owners',
    'reference_intent_and_record_use_shared_binding_owner',
}


def inventory(legacy, retained):
    by_name = defaultdict(list)
    for case in sorted(retained):
        module, _, method = case.split('.')
        if module in ('test_candidate_contracts', 'test_native_observations',
                      'test_guard_selection', 'test_shared_contracts', 'test_backend_constructor'):
            by_name[method.replace('test_outcome_for_', 'test_', 1)].append(case)
    fixtures = json.loads((TESTS/'fixtures/candidate_carryover.json').read_text())
    carried = defaultdict(list)
    for i, case in enumerate(fixtures['cases'], 1):
        carried[case['origin']].append(str(i))
    historical = {p.stem: p.read_text() for p in (RESOLVER/'historical').glob('*.rs')}
    rust = (RESOLVER/'consumer_inspection.rs').read_text()
    for case in legacy:
        module, cls, method = case.split('.')
        suite = module.removeprefix('test_')
        name = method.removeprefix('test_')
        links = []
        if name in PRIVATE:
            links.append('private: retain Python assertion')
        if name in INSPECTION:
            function = INSPECTION[name]
            if 'fn '+function+'(' not in rust:
                raise ValueError(function)
            links.append('inspection: '+function)
        for link in by_name[method]:
            links.append('counterpart: '+link)
        related = RELATED.get(name, RELATED.get(suite))
        if related and name not in PRIVATE:
            if related not in retained:
                raise ValueError(related)
            links.append('related: '+related)
        if case in carried:
            links.append('fixture: '+','.join(carried[case]))
        if '// '+cls+'.'+method+'\n' in historical.get(suite, ''):
            links.append('historical: '+suite+'.rs')
        if suite in CONTEXT:
            links.append('context: '+CONTEXT[suite])
        if not links:
            raise ValueError('Unclassified test '+case)
        yield case, links


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('legacy', type=Path)
    parser.add_argument('unit', type=Path)
    args = parser.parse_args()
    legacy, unit = (p.read_text().splitlines() for p in (args.legacy, args.unit))
    if len(set(legacy)) != 354 or len(legacy) != 354 or not unit or set(legacy).intersection(unit):
        parser.error('Expected 354 distinct legacy cases disjoint from unit discovery')
    counts = Counter()
    for case, links in inventory(legacy, set(unit)):
        print(case, *links, sep='\t')
        counts[links[0].split(':')[0]] += 1
    print(dict(counts), file=sys.stderr)


if __name__ == '__main__':
    main()
