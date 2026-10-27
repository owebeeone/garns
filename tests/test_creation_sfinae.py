"""Immediate dependent substitution rejects candidates without leaking effects."""

from pathlib import Path
import unittest

from garns import make_parser, parse_text, tree_document
from garns.frontend.module_collector import collect_modules
from garns.frontend.module_creation import create_components
from garns.frontend.instantiation_context import DiagnosticCode, RejectionKind, Severity


class CreationSfinaeTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.parser = make_parser()

    def create(self, source):
        path = Path("synthetic-sfinae.garns").resolve()
        collection = collect_modules(
            {path: tree_document(parse_text(source, self.parser), source, str(path))}
        )
        self.assertTrue(collection.passed, collection.diagnostics)
        return create_components(collection)

    def errors(self, result):
        return [d for d in result.diagnostics if d.severity is Severity.ERROR]

    def test_missing_dependent_member_rejects_candidate_and_primary_is_used(self):
        result = self.create(
            "module Provider {} module Choose<component C,type R> {record Fallback {id:R}} "
            "specialize<component X> module Choose<X,X.Item> {record Selected {id:Text}} "
            "create Provider as provider create Choose<provider,Text> as chosen"
        )
        self.assertEqual(self.errors(result), [])
        self.assertIn("Fallback", [i.name for i in result.objects])
        self.assertNotIn("Selected", [i.name for i in result.objects])
        self.assertEqual(len(result.candidate_rejections), 1)
        self.assertIs(result.candidate_rejections[0].kind, RejectionKind.SUBSTITUTION)

    def test_existing_public_parameter_selects_candidate_without_an_alias(self):
        result = self.create(
            "module Provider<public type Item> {} "
            "module Choose<component C,type R> {record Fallback {id:R}} "
            "specialize<component X> module Choose<X,X.Item> {record Selected {id:X.Item}} "
            "create Provider<Text> as provider create Choose<provider,Text> as chosen"
        )
        self.assertEqual(self.errors(result), [])
        self.assertIn("Selected", [i.name for i in result.objects])
        self.assertNotIn("Fallback", [i.name for i in result.objects])

    def test_private_parameter_rejects_candidate_instead_of_the_creation(self):
        result = self.create(
            "module Provider<type Item> {} module Choose<component C,type R> {} "
            "specialize<component X> module Choose<X,X.Item> {} "
            "create Provider<Text> as provider create Choose<provider,Text> as chosen"
        )
        self.assertEqual(self.errors(result), [])
        self.assertTrue(
            any("not public" in r.reason for r in result.candidate_rejections)
        )

    def test_no_viable_candidate_preserves_all_rejection_reasons(self):
        result = self.create(
            "module Provider {} module Choose<component C,type R>; "
            "specialize<component X> module Choose<X,X.First> {} "
            "specialize<component X> module Choose<X,X.Second> {} "
            "create Provider as provider create Choose<provider,Text> as chosen"
        )
        self.assertEqual(len(result.candidate_rejections), 2)
        self.assertTrue(any("First" in r.reason for r in result.candidate_rejections))
        self.assertTrue(any("Second" in r.reason for r in result.candidate_rejections))
        self.assertTrue(
            any(d.code is DiagnosticCode.NO_BODY for d in self.errors(result))
        )
        self.assertEqual(len(self.errors(result)[0].related), 2)

    def test_selected_body_failure_is_hard_and_does_not_fall_back(self):
        result = self.create(
            "module Provider<public type Item> {} "
            "module Choose<component C,type R> {record Fallback {id:R}} "
            "specialize<component X> module Choose<X,X.Item> {record Broken {id:Unknown}} "
            "create Provider<Text> as provider create Choose<provider,Text> as chosen"
        )
        self.assertTrue(
            any("unknown name: Unknown" in d.message for d in self.errors(result))
        )
        self.assertNotIn("Fallback", [i.name for i in result.objects])
        self.assertEqual(result.candidate_rejections, ())

    def test_non_dependent_typo_is_hard(self):
        result = self.create(
            "module Provider {} module Choose<component C,type R> {} "
            "specialize<component X> module Choose<X,Typo> {} "
            "create Provider as provider create Choose<provider,Text> as chosen"
        )
        self.assertTrue(
            any("unknown name: Typo" in d.message for d in self.errors(result))
        )
        self.assertEqual(result.candidate_rejections, ())

    def test_alias_definition_failure_is_outside_immediate_context(self):
        result = self.create(
            "module Provider {public type Item=Unknown} "
            "module Choose<component C,type R> {} "
            "specialize<component X> module Choose<X,X.Item> {} "
            "create Provider as provider create Choose<provider,Text> as chosen"
        )
        self.assertTrue(self.errors(result))
        self.assertEqual(result.candidate_rejections, ())

    def test_discarded_deep_lookup_does_not_publish_usage(self):
        result = self.create(
            "module Provider {public record Container {id:Text}} "
            "module Choose<component C,type R> {} "
            "specialize<component X> module Choose<X,X.Container.Absent> {} "
            "create Provider as provider create Choose<provider,Text> as chosen"
        )
        self.assertEqual(self.errors(result), [])
        container = next(i for i in result.objects if i.name == "Container")
        self.assertFalse(any(use.target == container.identity for use in result.uses))
        self.assertEqual(result.statistics().components, 2)
        self.assertTrue(result.is_frozen)

    def test_valid_but_losing_candidate_does_not_publish_usage(self):
        result = self.create(
            "module Provider {public type Item=Text} "
            "module Choose<component C,type R,type S> {} "
            "specialize<component X,type V> module Choose<X,X.Item,V> {} "
            "specialize<component X> module Choose<X,Text,Integer> {} "
            "create Provider as provider create Choose<provider,Text,Integer> as chosen"
        )
        # The two headers are intentionally incomparable: ambiguity must not
        # commit either candidate's speculative reference effects.
        self.assertTrue(any("ambiguous" in d.message for d in self.errors(result)))
        item = next(i for i in result.objects if i.name == "Item")
        self.assertFalse(any(use.target == item.identity for use in result.uses))

    def test_bound_module_parameter_supports_dependent_public_member(self):
        result = self.create(
            "module Provider<public type Item> {} "
            "module Choose<module M,type R> {record Fallback {id:R}} "
            "specialize<module X> module Choose<X,X.Item> {record Selected {id:X.Item}} "
            "create Provider<Text> as provider create Choose<provider,Text> as chosen"
        )
        self.assertEqual(self.errors(result), [])
        self.assertIn("Selected", [i.name for i in result.objects])

    def test_member_on_non_scope_and_wrong_member_category_reject_candidates(self):
        result = self.create(
            "module Choose<type T,type R> {record Fallback {id:R}} "
            "specialize<type X> module Choose<X,X.Item> {} "
            "create Choose<Text,Integer> as chosen"
        )
        self.assertEqual(self.errors(result), [])
        self.assertEqual(len(result.candidate_rejections), 1)
        result = self.create(
            "module Provider {public record Shape {Item:Text}} "
            "module Choose<type T,type R> {record Fallback {id:R}} "
            "specialize<type X> module Choose<X,X.Item> {} "
            "create Provider as provider create Choose<provider.Shape,Text> as chosen"
        )
        self.assertEqual(self.errors(result), [])
        self.assertTrue(
            any("not a supported type" in r.reason for r in result.candidate_rejections)
        )

    def test_unknown_requested_name_is_still_hard_outside_substitution(self):
        result = self.create(
            "module Provider {} module Consumer {record Row {id:provider.Absent}} "
            "create Provider as provider create Consumer as consumer"
        )
        self.assertTrue(self.errors(result))
        self.assertEqual(result.candidate_rejections, ())

    def test_undeducible_parameter_is_recorded_as_candidate_rejection(self):
        result = self.create(
            "module Choose<type T> {} "
            "specialize<type X> module Choose<X.Item> {} create Choose<Text> as chosen"
        )
        self.assertEqual(self.errors(result), [])
        self.assertIs(result.candidate_rejections[0].kind, RejectionKind.UNDEDUCED)

    def test_only_winning_candidate_publishes_reference_effects(self):
        template = (
            "module Outer {public type Spare=Text create Choose<ARG,Text> as chosen} "
            "module Choose<type T,type U> {} "
            "specialize<type X> module Choose<X,root.Spare> {} "
            "specialize module Choose<Integer,Text> {} "
            "create Outer as root"
        )
        losing = self.create(template.replace("ARG", "Integer"))
        self.assertEqual(self.errors(losing), [])
        spare = next(i for i in losing.objects if i.name == "Spare")
        self.assertFalse(any(use.target == spare.identity for use in losing.uses))
        winning = self.create(template.replace("ARG", "Boolean"))
        self.assertEqual(self.errors(winning), [])
        spare = next(i for i in winning.objects if i.name == "Spare")
        self.assertTrue(any(use.target == spare.identity for use in winning.uses))

    def test_public_parameter_visibility_also_applies_outside_sfinae(self):
        for visibility, expected_errors in [("public ", False), ("", True)]:
            with self.subTest(visibility=visibility):
                result = self.create(
                    "module Provider<" + visibility + "type Item> {} "
                    "module Consumer {record Row {id:provider.Item}} "
                    "create Provider<Text> as provider create Consumer as consumer"
                )
                self.assertEqual(bool(self.errors(result)), expected_errors)

    def test_public_primary_parameter_survives_partial_specialization(self):
        result = self.create(
            "module Provider<public type Item> {} "
            "specialize<type U> module Provider<list<U>> {} "
            "module Consumer {record Row {id:provider.Item}} "
            "create Provider<list<Text>> as provider create Consumer as consumer"
        )
        self.assertEqual(self.errors(result), [])
        field = next(i for i in result.objects if i.name == "id")
        value = result.resolved_types[field.identity].value
        self.assertEqual(value.constructor, "list")
        self.assertEqual(value.arguments[0].value.constructor, "Text")

    def test_equivalent_dependent_paths_allow_ordering_by_other_arguments(self):
        result = self.create(
            "module Provider<public type Item> {} "
            "module Choose<component C,type R,type S> {} "
            "specialize<component X,type V> module Choose<X,X.Item,V> {record General {id:Text}} "
            "specialize<component Y> module Choose<Y,Y.Item,Integer> {record Specific {id:Text}} "
            "create Provider<Text> as provider create Choose<provider,Text,Integer> as chosen"
        )
        self.assertEqual(self.errors(result), [])
        self.assertIn("Specific", [i.name for i in result.objects])
        self.assertNotIn("General", [i.name for i in result.objects])

    def test_unsupported_candidate_syntax_is_not_silently_discarded(self):
        result = self.create(
            "module Choose<type T> {} "
            "specialize<type X> module Choose<optional<X>> {} create Choose<Text> as chosen"
        )
        self.assertTrue(
            any(d.code is DiagnosticCode.UNSUPPORTED for d in self.errors(result))
        )
        self.assertEqual(result.candidate_rejections, ())

    def test_probe_cannot_allocate_a_not_yet_created_constant_component(self):
        result = self.create(
            "module Provider<public type Item> {} module Choose<type T> {} "
            "specialize module Choose<future.Item> {} "
            "create Choose<Text> as chosen create Provider<Text> as future"
        )
        self.assertTrue(
            any(d.code is DiagnosticCode.UNSUPPORTED for d in self.errors(result))
        )
        self.assertEqual(result.statistics().components, 1)
        self.assertEqual(result.objects[0].name, "future")


if __name__ == "__main__":
    unittest.main()
