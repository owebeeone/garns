"""Declaration adapters share binding and specialization rather than selecting locally."""
import unittest

import test_constant_arguments as fixtures
from pathlib import Path
from garns.parser import parse_text, tree_document
from garns.frontend.resolver import Resolver
from garns.frontend.module_collector import collect_modules
from garns.frontend.module_creation import create_components
from garns.frontend.instantiation_context import Severity


class GenericDeclarationTests(unittest.TestCase):
    setUpClass = classmethod(fixtures.ConstantArgumentTests.setUpClass.__func__)
    routes = fixtures.ConstantArgumentTests.routes

    def rejected_by_both(self, source):
        path = Path('generic-errors.garns').resolve()
        document = tree_document(parse_text(source, self.parser), source, str(path))
        report = Resolver({path: document}).run()
        self.assertTrue(report['diagnostics'])
        context = create_components(collect_modules({path: document}))
        self.assertTrue(any(d.severity is Severity.ERROR for d in context.diagnostics))
        return report, context
    def test_type_and_record_specializations_in_both_routes(self):
        for declaration, specialization in (
            ('type Item<type T> = T', 'specialize type Item<Text> = Integer'),
            ('record Item<type T> {value:T}', 'specialize record Item<Text> {value:Integer}'),
            ('intent Item<type T> : T', 'specialize intent Item<Text> : Integer'),
            ('value Item<type T> = T', 'specialize value Item<Text> = Integer'),
        ):
            with self.subTest(declaration=declaration):
                self.routes('module M {public '+declaration+' '+specialization+
                            ' public record Row {item:Item<Text>}} export create M as x')

    def test_parameterized_alias_primary_full_and_partial(self):
        for specialization in ('', 'specialize alias Items<Text> = Text;',
                               'specialize<type T> alias Items<list<T>> = T;'):
            with self.subTest(specialization=specialization):
                self.routes('module M {public alias Items<type T> = list<T>; '+specialization+
                            ' public record Row {item:Items<Text>}} export create M as x')

    def test_module_alias_does_not_allocate_until_created(self):
        self.routes('module Storage<type T> {public type Item=T} '
                    'alias Chosen<type T> = Storage<T>; export create Chosen<Text> as x')

    def test_callable_alias_preserves_callee_kind(self):
        self.routes('module Logic {public predicate Positive(v:Integer)=v>0} '
                    'alias Check = Logic.Positive; module Consumer<policy P> {} '
                    'export create Consumer<Check> as x')

    def test_component_alias_shares_existing_allocation(self):
        _, context = self.routes('module Storage {} export create Storage as original '
                    'alias Existing = original; module Consumer<component C> {} '
                    'export create Consumer<Existing> as consumer')
        components = {item.component.identity for item in context.objects if item.component}
        self.assertEqual(len(components), 2)

    def test_alias_specialization_dependent_target_failure_uses_primary(self):
        resolver, context = self.routes('module M {public alias Choose<type T> = T; '
                    'specialize<type T> alias Choose<list<T>> = T.Missing; '
                    'public record Row {item:Choose<list<Text>>}} export create M as x')
        self.assertTrue(context.candidate_rejections)

    def test_value_alias_specialization_operand_failure_uses_primary(self):
        self.routes('alias Choose<value V:Integer> = V; '
                    'specialize<value V:Integer> alias Choose<V> = V+"_x" '
                    'module Consumer<value N:Integer> {} export create Consumer<Choose<1>> as x')

    def test_dependent_pattern_failure_direct_and_through_alias(self):
        for expression in ('T.Missing', 'Extract<T>'):
            with self.subTest(expression=expression):
                _, context = self.routes(
                    'module M {public alias Extract<type T> = T.Missing; '
                    'public alias Choose<type T,type U> = T; '
                    'specialize<type T> alias Choose<T,'+expression+'> = T; '
                    'public record Row {item:Choose<Text,Integer>}} export create M as x')
                self.assertTrue(context.candidate_rejections)

    def test_dependent_value_pattern_failure_direct_and_through_alias(self):
        for expression in ('V+"_x"', 'Label<V>'):
            with self.subTest(expression=expression):
                self.routes('alias Label<value V:Integer> = V+"_x"; '
                    'alias Choose<value V:Integer,value W:Integer> = V; '
                    'specialize<value V:Integer> alias Choose<V,'+expression+'> = V; '
                    'module Consumer<value N:Integer> {} export create Consumer<Choose<1,2>> as x')

    def test_needed_dependent_candidate_default_rejects_candidate(self):
        _, context = self.routes(
            'module M {public alias Choose<type T> = T; '
            'specialize<type T,type U=T.Missing> alias Choose<list<T>> = U; '
            'public record Row {item:Choose<list<Text>>}} export create M as x')
        self.assertTrue(context.candidate_rejections)

    def test_unused_dependent_default_is_not_evaluated(self):
        self.routes('module M {public alias Choose<type T,type U> = U; '
            'specialize<type T,type U=T.Missing> alias Choose<T,list<U>> = U; '
            'public record Row {item:Choose<Text,list<Integer>>}} export create M as x')

    def test_selected_non_alias_body_failure_is_hard(self):
        self.rejected_by_both('module M {module Box<type T> {public type Result=T.Missing} '
            'public alias Choose<type T,type U> = U; '
            'specialize<type T> alias Choose<T,Box<T>.Result> = T; '
            'public record Row {item:Choose<Integer,Text>}} export create M as x')

    def test_no_viable_nested_selection_rejects_outer_candidate(self):
        _, context = self.routes('module M {module Only<type T>; '
            'specialize module Only<Text> {public type Result=Text} '
            'public alias Read<type T> = Only<T>.Result; '
            'public alias Choose<type T,type U> = U; '
            'specialize<type T> alias Choose<T,Read<T>> = T; '
            'public record Row {item:Choose<Integer,Text>}} export create M as x')
        self.assertTrue(context.candidate_rejections)

    def test_ambiguous_nested_selection_is_hard(self):
        self.rejected_by_both('module M {module Only<type A,type B>; '
            'specialize<type T> module Only<T,Text> {public type Result=Text} '
            'specialize<type U> module Only<Text,U> {public type Result=Text} '
            'public alias Read<type T> = Only<T,Text>.Result; '
            'public alias Choose<type T,type U> = U; '
            'specialize<type T> alias Choose<T,Read<T>> = T; '
            'public record Row {item:Choose<Text,Text>}} export create M as x')

    def test_recursive_alias_is_a_hard_error(self):
        self.rejected_by_both('module M {public alias Loop<type T> = Loop<T>; '
            'public record Row {item:Loop<Text>}} export create M as x')

    def test_bad_explicit_value_does_not_reject_candidates(self):
        self.rejected_by_both('module M<value N:Integer> {} '
            'specialize module M<1> {} export create M<"bad"> as x')


if __name__ == '__main__':
    unittest.main()
