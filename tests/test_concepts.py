"""Gate A promoted Ref/Symbol concept and module guard adapter fixtures."""
from pathlib import Path
import unittest

from garns.parser import make_parser, parse_text, tree_document
from garns.frontend.resolver import Resolver
from garns.values import BooleanValue


class ConceptsTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.parser = make_parser()

    def resolve(self, source):
        path = Path('concepts.garns').resolve()
        document = tree_document(parse_text(source, self.parser), source, str(path))
        resolver = Resolver({path: document})
        resolver.run()
        return resolver

    def valid(self, source):
        resolver = self.resolve(source)
        self.assertEqual(resolver.report()['diagnostics'], [])
        return resolver

    def codes(self, source):
        return {d.code for d in self.resolve(source).diagnostics}

    def test_named_concept_and_boolean_argument(self):
        resolver = self.valid('concept Positive<value N:Integer> = evaluate(N > 0) '
            'module M<value N:Integer> requires evaluate(Positive<N>) {} '
            'export create M<2> as x')
        self.assertTrue(resolver.components)
        resolver = self.valid('concept Yes = evaluate(true) '
            'module M<value B:Boolean> {} export create M<Yes> as x')
        actual = next(iter(next(iter(resolver.components.values())).env.values()))
        self.assertEqual(actual.symbol.constant, BooleanValue(True))

    def test_false_local_requirement_and_family_requirement(self):
        prefix = 'module F<value N:Integer> requires evaluate(N > 0) {} '
        self.assertIn('E_TEMPLATE_REQUIREMENT', self.codes(prefix+'export create F<0> as x'))
        self.valid(prefix+'specialize module F<0> {} export create F<0> as x')
        self.assertIn('E_TEMPLATE_REQUIREMENT', self.codes(
            'module F<value N:Integer> requires all evaluate(N > 0) {} '
            'specialize module F<0> {} export create F<0> as x'))
        self.valid('module F<value N:Integer> requires all evaluate(N >= 0) '
            'requires evaluate(N > 0) {} specialize module F<0> {} export create F<0> as x')

    def test_guarded_identical_patterns_filter_before_ordering(self):
        source = ('module F<value N:Integer> {} '
            'specialize module F<1> requires evaluate(true) {} '
            'specialize module F<1> requires evaluate(false) {} export create F<1> as x')
        resolver = self.valid(source)
        chosen = next(iter(resolver.components.values())).symbol
        self.assertEqual(chosen.node['span']['start'], source.index('specialize'))
        self.assertIn('E_SPECIALIZATION_AMBIGUOUS', self.codes(source.replace('evaluate(false)', 'evaluate(1 < 2)')))

    def test_plan_c5_general_patterns_and_primary_fallback(self):
        prefix = ('module F<value N:Integer> {} '
            'specialize<value N:Integer> module F<N> requires evaluate(N > 0) {} '
            'specialize<value N:Integer> module F<N> requires evaluate(N < 0) {} ')
        for number, marker in ((1, 'specialize<'), (-1, 'specialize<value N:Integer> module F<N> requires evaluate(N <'),
                               (0, 'module F')):
            with self.subTest(number=number):
                resolver = self.valid(prefix+'export create F<'+str(number)+'> as x')
                selected = next(iter(resolver.components.values())).symbol
                self.assertEqual(selected.node['span']['start'], prefix.index(marker))
        self.assertIn('E_SPECIALIZATION_AMBIGUOUS', self.codes(
            prefix.replace('N < 0', 'N >= 0')+'export create F<1> as x'))

    def test_primary_only_family_and_duplicate_clauses(self):
        for source in (
            'module F<value N:Integer> {} specialize module F<1> requires all evaluate(true) {}',
            'module F<value N:Integer> requires evaluate(true) requires evaluate(false) {}'):
            with self.subTest(source=source):
                self.assertIn('E_TEMPLATE_REQUIREMENT', self.codes(source))

    def test_supports_missing_dependent_member_and_short_circuit(self):
        prefix = ('concept Has<module M> = supports(M.Key) '
                  'module Yes {public type Key=Integer} module No {} '
                  'module F<module M> requires evaluate(Has<M>) {} ')
        self.valid(prefix+'export create F<Yes> as x')
        self.assertIn('E_TEMPLATE_REQUIREMENT', self.codes(prefix+'export create F<No> as x'))
        codes = self.codes('concept Has<module M> = supports(M.missing) and evaluate(M.missing) '
            'module No {} module F<module M> requires evaluate(Has<M>) {} export create F<No> as x')
        self.assertEqual(codes, {'E_TEMPLATE_REQUIREMENT'})

    def test_supports_false_value_differs_from_evaluate_false(self):
        prefix = 'module A<public value enabled:Boolean> {} concept C<module M> = '
        suffix = ' module F<module M> requires evaluate(C<M>) {} export create F<A<false>> as x'
        self.valid(prefix+'supports(M.enabled)'+suffix)
        self.assertEqual(self.codes(prefix+'evaluate(M.enabled)'+suffix), {'E_TEMPLATE_REQUIREMENT'})

    def test_supports_typechecks_calls_without_evaluating_runtime_body(self):
        prefix = ('module A {public predicate Check(x:Integer)=true} '
                  'concept C<module M> = supports(M.Check(')
        suffix = ')) module F<module M> requires evaluate(C<M>) {} export create F<A> as x'
        self.valid(prefix+'1'+suffix)
        self.assertEqual(self.codes(prefix+'"x"'+suffix), {'E_TEMPLATE_REQUIREMENT'})
        self.assertEqual(self.codes(prefix+''+suffix), {'E_TEMPLATE_REQUIREMENT'})
        self.assertIn('E_CONSTANT_UNSUPPORTED', self.codes(
            'module A {public predicate Check(x:Integer)=true} '
            'concept C<module M> = evaluate(M.Check(1)) '
            'module F<module M> requires evaluate(C<M>) {} export create F<A> as x'))

    def test_concept_specialization_false_does_not_retry_primary(self):
        source = ('concept C<value N:Integer> = evaluate(true) '
            'specialize concept C<1> = evaluate(false) '
            'module F<value N:Integer> requires evaluate(C<N>) {} export create F<1> as x')
        self.assertEqual(self.codes(source), {'E_TEMPLATE_REQUIREMENT'})
        self.valid(source.replace('evaluate(false)', 'evaluate(true)'))

    def test_nongeneric_module_guards_have_positioned_outcomes_in_both_routes(self):
        from garns.frontend.module_collector import collect_modules
        from garns.frontend.module_creation import create_components
        from garns.frontend.instantiation_context import Severity
        for role in ('requires', 'requires all'):
            for flag in ('true', 'false'):
                source = 'module M '+role+' evaluate('+flag+') {}\nexport create M as x'
                with self.subTest(role=role, flag=flag):
                    resolver = self.resolve(source)
                    path = Path('concepts.garns').resolve()
                    document = tree_document(parse_text(source, self.parser), source, str(path))
                    context = create_components(collect_modules({path: document}))
                    errors = [d for d in context.diagnostics if d.severity is Severity.ERROR]
                    if flag == 'true':
                        self.assertEqual(resolver.diagnostics, [])
                        self.assertEqual(errors, [])
                    else:
                        self.assertEqual({d.code for d in resolver.diagnostics}, {'E_TEMPLATE_REQUIREMENT'})
                        self.assertTrue(all(d.line == 1 and d.column == source.index(role)+1
                                            for d in resolver.diagnostics))
                        self.assertTrue(errors)
                        self.assertTrue(all('requirement is false' in d.message for d in errors))
                        self.assertTrue(all(d.origin.site.line > 0 and d.origin.site.column > 0 for d in errors))

    def test_supports_named_call_arguments_bind_by_name(self):
        prefix = ('module A {public predicate Check(x:Integer,y:Text)=true} '
                  'concept C<module M> = supports(M.Check(')
        suffix = ')) module F<module M> requires evaluate(C<M>) {} export create F<A> as x'
        for arguments in ('x=1,y="a"', 'y="a",x=1', '1,y="a"'):
            with self.subTest(arguments=arguments):
                self.valid(prefix+arguments+suffix)
        for arguments in ('wrong=1,y="a"', 'x=1,x=2', '1,x=2', 'x=1', 'y=1,x="a"'):
            with self.subTest(arguments=arguments):
                resolver = self.resolve(prefix+arguments+suffix)
                self.assertEqual({d.code for d in resolver.diagnostics}, {'E_TEMPLATE_REQUIREMENT'})
                self.assertTrue(all('requirement is false' in d.message for d in resolver.diagnostics))
        one = ('module A {public predicate Check(x:Integer)=true} '
               'concept C<module M> = supports(M.Check(')
        self.valid(one+'x=1'+suffix)
        self.assertEqual(self.codes(one+'wrong=1'+suffix), {'E_TEMPLATE_REQUIREMENT'})

    def test_guarded_full_duplicates_are_rejected_at_registration(self):
        source = ('module M<type T> {} '
            'specialize module M<Text> requires evaluate(true) {} '
            'specialize module M<Text> requires evaluate(true) {} '
            'export create M<Integer> as x')
        resolver = self.resolve(source)
        self.assertEqual({d.code for d in resolver.diagnostics}, {'E_DUPLICATE_SPECIALIZATION'})
        duplicate = resolver.diagnostics[0]
        self.assertEqual(duplicate.column, source.index('specialize', source.index('specialize')+1)+1)
        distinct = source.replace('evaluate(true)', 'evaluate(1 < 2)', 1)
        self.valid(distinct)
        self.assertEqual(self.codes(distinct.replace('M<Integer> as x', 'M<Text> as x')),
                         {'E_SPECIALIZATION_AMBIGUOUS'})

    def test_guarded_partial_duplicates_are_alpha_and_position_independent(self):
        for left, right in (
                ('specialize<value N:Integer> module F<N> requires evaluate(N > 0) {}',
                 'specialize<value Count:Integer> module F<Count> requires evaluate(Count > 0) {}'),
                ('specialize<type T> module F<list<T>> requires supports(T.Key) {}',
                 'specialize<type U> module F<list<U>> requires supports(U.Key) {}')):
            primary = 'module F<value N:Integer> {}' if 'value N' in left else 'module F<type T> {}'
            actual = '0' if 'value N' in left else 'Integer'
            source = primary+'\n'+left+'\n\n'+right+'\nexport create F<'+actual+'> as x'
            with self.subTest(source=source):
                self.assertEqual(self.codes(source), {'E_DUPLICATE_SPECIALIZATION'})
        self.assertEqual(self.codes('module F<type T,type U> {} '
            'specialize<type T,type U> module F<list<T>,list<U>> requires supports(T.Key) {} '
            'specialize<type Y,type X> module F<list<X>,list<Y>> requires supports(X.Key) {} '
            'export create F<Integer,Text> as x'), {'E_DUPLICATE_SPECIALIZATION'})
        self.valid('module F<type T> {} '
            'specialize<type T> module F<list<T>> requires supports(T.T) {} '
            'specialize<type U> module F<list<U>> requires supports(U.U) {} '
            'export create F<Integer> as x')

    def test_cycles_and_closed_errors_are_hard(self):
        self.assertIn('E_CONCEPT_CYCLE', self.codes('concept Loop = evaluate(Loop)'))
        self.assertIn('E_NAME', self.codes('concept Bad = supports(Missing)'))
        self.assertIn('E_CONSTANT_INVALID_VALUE', self.codes('concept Bad = true'))
        self.assertIn('E_CONSTANT_OPERAND_TYPE', self.codes('concept Bad = evaluate(1)'))

    def test_generic_conditions_are_pending_until_application(self):
        resolver = self.valid('module F<value N:Integer> requires evaluate(N > 0) {}')
        self.assertTrue(any(o.get('reason') == 'pending template requirement' for o in resolver.obligations))
        self.assertEqual(self.codes('module F<value N:Integer> requires evaluate(N > 0) {} '
            'export create F<0> as x'), {'E_TEMPLATE_REQUIREMENT'})


if __name__ == '__main__':
    unittest.main()
