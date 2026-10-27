"""Parser-backed acceptance cases for the standalone candidate creation pass."""

from pathlib import Path
import unittest

from garns import make_parser, parse_text, tree_document
from garns.frontend.module_collector import collect_modules
from garns.frontend.module_creation import create_components
from garns.frontend.instantiation_context import DiagnosticCode, Severity
from garns.frontend.creation_binding import TypeValue


class ModuleCreationTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.parser = make_parser()

    def create(self, source, **limits):
        path = Path("synthetic-creation.garns").resolve()
        doc = tree_document(parse_text(source, self.parser), source, str(path))
        collection = collect_modules({path: doc})
        self.assertTrue(collection.passed, collection.diagnostics)
        return collection, create_components(collection, **limits)

    def errors(self, result):
        return [d for d in result.diagnostics if d.severity is Severity.ERROR]

    def test_two_parents_create_four_children_with_identical_arguments(self):
        _, result = self.create(
            "module A<type T> {record Row {id:T}} "
            "module B<type T> {create A<T> as left create A<T> as right} "
            "export create B<Text> as east export create B<Text> as west"
        )
        self.assertEqual(self.errors(result), [])
        self.assertEqual(result.statistics().components, 6)
        children = [i for i in result.objects if i.name in {"left", "right"}]
        self.assertEqual(len({i.component.identity for i in children}), 4)
        self.assertEqual([p.name for p in children[0].path()], ["east", "left"])
        self.assertTrue(all(i.component.is_frozen for i in result.objects))

    def test_nested_capture_alias_resolves_per_enclosing_creation(self):
        _, result = self.create(
            "module B<type T> {type X=T "
            "module C {module A {record Row {id:X}} create A as a} create C as c} "
            "create B<Text> as text create B<Integer> as integer"
        )
        self.assertEqual(self.errors(result), [])
        ids = [i for i in result.objects if i.name == "id"]
        self.assertEqual(
            [result.resolved_types[i.identity].value.constructor for i in ids],
            ["Text", "Integer"],
        )
        self.assertEqual(
            [p.name for p in ids[0].path()], ["text", "c", "a", "Row", "id"]
        )

    def test_missing_extra_wrong_kind_unknown_names_and_unused_invalid_child(self):
        cases = [
            "module A<type T> {} create A as bad",
            "module A {} create A<Text> as bad",
            "module A<component C> {} create A<Text> as bad",
            "module A {} create Missing as bad",
            "module A {record Row {id:Missing}} create A as bad",
            "module A<type T> {} module B {create A as never_used} create B as root",
        ]
        for source in cases:
            with self.subTest(source=source):
                _, result = self.create(source)
                self.assertTrue(self.errors(result))
                self.assertTrue(result.is_frozen)

    def test_default_uses_preceding_bound_formal(self):
        _, result = self.create(
            "module A<type T, type U=T> {record Row {id:U}} " "create A<Text> as app"
        )
        self.assertEqual(self.errors(result), [])
        field = next(i for i in result.objects if i.name == "id")
        self.assertEqual(
            result.resolved_types[field.identity].value.constructor, "Text"
        )

    def test_exact_and_partial_selection_and_no_inventory_for_unselected_body(self):
        collection, result = self.create(
            "module Box<type T> {record Plain {id:T}} "
            "specialize<type U> module Box<list<U>> {record Many {id:U}} "
            "specialize module Box<Text> {record Exact {id:Text}} "
            "create Box<Text> as one create Box<list<Integer>> as many"
        )
        self.assertEqual(self.errors(result), [])
        names = [i.name for i in result.objects]
        self.assertIn("Exact", names)
        self.assertIn("Many", names)
        self.assertNotIn("Plain", names)
        family = next(iter(collection.files.values())).scope.lookup("Box")
        self.assertEqual(dict(family.full), {})
        self.assertEqual(family.partial, ())
        field = next(
            i
            for i in result.objects
            if i.parent and i.parent.name == "Many" and i.name == "id"
        )
        self.assertEqual(
            result.resolved_types[field.identity].value.constructor, "Integer"
        )

    def test_ambiguity_retains_both_declaration_origins(self):
        _, result = self.create(
            "module A<type T> {} "
            "specialize module A<Text> {} specialize module A<Text> {} "
            "create A<Text> as app"
        )
        self.assertEqual(len(self.errors(result)), 1)
        self.assertIn("ambiguous", self.errors(result)[0].message)
        self.assertEqual(len(self.errors(result)[0].related), 2)

    def test_owned_cycle_and_argument_changing_expansion_are_bounded(self):
        _, cycle = self.create("module A {create A as child} create A as app")
        self.assertTrue(any(d.code is DiagnosticCode.CYCLE for d in self.errors(cycle)))
        _, expanding = self.create(
            "module A<type T> {create A<list<T>> as child} " "create A<Text> as app",
            max_depth=6,
        )
        self.assertTrue(
            any(d.code is DiagnosticCode.LIMIT for d in self.errors(expanding))
        )
        self.assertLessEqual(expanding.statistics().components, 6)

    def test_alias_cycle_and_forward_component_dependency_are_distinguished(self):
        _, result = self.create(
            "module A {type X=Y type Y=X record Row {id:X}} " "create A as root"
        )
        self.assertTrue(
            any(d.code is DiagnosticCode.CYCLE for d in self.errors(result))
        )
        _, shared = self.create(
            "module A {} module B<component C> {} " "create B<a> as b create A as a"
        )
        self.assertEqual(self.errors(shared), [])
        a = next(i for i in shared.objects if i.name == "a")
        b = next(i for i in shared.objects if i.name == "b")
        self.assertIs(b.component.references["C"], a.component)
        self.assertEqual(shared.statistics().components, 2)

    def test_unsupported_forms_are_errors_not_successful_silent_gaps(self):
        _, result = self.create(
            "module A<type T> {record Row {id:optional<T>}} " "create A<Text> as root"
        )
        self.assertTrue(
            any(d.code is DiagnosticCode.UNSUPPORTED for d in self.errors(result))
        )

    def test_creation_and_binding_origins_include_selected_definition(self):
        _, result = self.create(
            "module A<type T> {record Row {id:T}} " "create A<Text> as root"
        )
        root = result.objects[0]
        self.assertIn(
            root.component.definition.selected_body.origin, root.component.origin.causes
        )
        binding = next(iter(root.component.definition.environment.bindings.values()))
        self.assertIn(binding.origin, root.component.origin.causes)

    def test_qualified_record_references_allow_finite_mutual_reference_graph(self):
        _, result = self.create(
            "module A {public record Row {id:Text} record Link {target:b.Row}} "
            "module B {public record Row {id:Text} record Link {target:a.Row}} "
            "create A as a create B as b"
        )
        self.assertEqual(self.errors(result), [])
        self.assertEqual(result.statistics().components, 2)
        targets = [i for i in result.objects if i.name == "target"]
        self.assertNotEqual(
            result.resolved_types[targets[0].identity].key,
            result.resolved_types[targets[1].identity].key,
        )

    def test_qualified_private_type_is_rejected_even_in_same_source_file(self):
        _, result = self.create(
            "module A {private record Row {id:Text}} "
            "module B {record Link {target:a.Row}} create A as a create B as b"
        )
        self.assertTrue(any("not public" in d.message for d in self.errors(result)))

    def test_owned_record_types_preserve_component_identity(self):
        _, result = self.create(
            "module A {public record Row {id:Text} record Link {row:Row}} "
            "create A as a create A as b"
        )
        self.assertEqual(self.errors(result), [])
        rows = [i for i in result.objects if i.name == "row"]
        self.assertNotEqual(
            result.resolved_types[rows[0].identity].key,
            result.resolved_types[rows[1].identity].key,
        )

    def test_module_family_parameter_creates_fresh_supplied_definitions(self):
        _, result = self.create(
            "module A<type T> {record Row {id:T}} "
            "module B<module Maker<type T>> {create Maker<Text> as left create Maker<Text> as right} "
            "create B<A> as app"
        )
        self.assertEqual(self.errors(result), [])
        self.assertEqual(result.statistics().components, 3)

    def test_partial_order_prefers_exact_over_partial_and_repeated_variables_unify(
        self,
    ):
        _, result = self.create(
            "module A<type T> {record Plain {id:T}} "
            "specialize<type U> module A<list<U>> {record Many {id:U}} "
            "specialize module A<list<Text>> {record Exact {id:Text}} "
            "create A<list<Text>> as app"
        )
        self.assertEqual(self.errors(result), [])
        self.assertIn("Exact", [i.name for i in result.objects])
        self.assertNotIn("Many", [i.name for i in result.objects])
        _, repeated = self.create(
            "module A<type T,type U> {record Plain {id:T}} "
            "specialize<type V> module A<V,V> {record Same {id:V}} "
            "create A<Text,Integer> as different create A<Text,Text> as same"
        )
        self.assertEqual(self.errors(repeated), [])
        self.assertEqual(sum(i.name == "Same" for i in repeated.objects), 1)

    def test_successfully_terminating_argument_dependent_recursion(self):
        _, result = self.create(
            "module A<type T> {create A<Text> as child} "
            "specialize module A<Text> {record End {id:Text}} "
            "create A<Integer> as app"
        )
        self.assertEqual(self.errors(result), [])
        self.assertEqual(result.statistics().components, 2)

    def test_circular_binding_is_not_a_grounded_reference_cycle(self):
        _, result = self.create(
            "module A<component C> {} " "create A<b> as a create A<a> as b"
        )
        self.assertTrue(
            any(d.code is DiagnosticCode.CYCLE for d in self.errors(result))
        )

    def test_component_to_module_projection_keeps_arguments_but_creates_fresh_child(
        self,
    ):
        _, result = self.create(
            "module A<type T> {record Row {id:T}} "
            "module B<module Definition> {create Definition as copy} "
            "create A<Text> as original create B<original> as consumer"
        )
        self.assertEqual(self.errors(result), [])
        original = next(i for i in result.objects if i.name == "original")
        copy = next(i for i in result.objects if i.name == "copy")
        self.assertIs(copy.component.definition, original.component.definition)
        self.assertNotEqual(copy.component.identity, original.component.identity)

    def test_unused_module_family_still_checks_declared_parameter_kinds(self):
        _, result = self.create(
            "module A<component C> {} "
            "module B<module Maker<type T>> {} create B<A> as bad"
        )
        self.assertTrue(self.errors(result))

    def test_module_is_not_a_field_type_or_container_element_type(self):
        for field_type in ("A", "list<A>"):
            with self.subTest(field_type=field_type):
                _, result = self.create(
                    "module A {} module B {record Row {id:"
                    + field_type
                    + "}} create B as root"
                )
                self.assertTrue(self.errors(result))


if __name__ == "__main__":
    unittest.main()
