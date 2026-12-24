"""Gate A promoted Ref/Symbol concept and module guard adapter fixtures."""
from pathlib import Path
import unittest
from test_shared_contracts import ConceptsCases

from garns.parser import parse_document
from garns.frontend.resolver import Resolver
from garns.constant_types import BooleanValue


class ConceptsTests(ConceptsCases, unittest.TestCase):
    def resolve(self, source):
        path = Path('concepts.garns').resolve()
        document = parse_document(source, str(path))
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
        resolver = self.valid('concept Positive[value N:Integer] = evaluate(N > 0) module M[value N:Integer] requires evaluate(Positive[N]) {} export create M[2] as x')
        self.assertTrue(resolver.components)
        resolver = self.valid('concept Yes = evaluate(true) module M[value B:Boolean] {} export create M[Yes] as x')
        actual = next(iter(next(iter(resolver.components.values())).env.values()))
        self.assertEqual(actual.symbol.constant, BooleanValue(True))

    def test_guarded_identical_patterns_filter_before_ordering(self):
        source = ('module F[value N:Integer] {} specialize module F[1] requires evaluate(true) {} specialize module F[1] requires evaluate(false) {} export create F[1] as x')
        resolver = self.valid(source)
        chosen = next(iter(resolver.components.values())).symbol
        self.assertEqual(chosen.node['span']['start'], source.index('specialize'))
        self.assertIn('E_SPECIALIZATION_AMBIGUOUS', self.codes(source.replace('evaluate(false)', 'evaluate(1 < 2)')))

    def test_plan_c5_general_patterns_and_primary_fallback(self):
        prefix = ('module F[value N:Integer] {} specialize[value N:Integer] module F[N] requires evaluate(N > 0) {} specialize[value N:Integer] module F[N] requires evaluate(N < 0) {} ')
        for number, marker in ((1, 'specialize['), (-1, 'specialize[value N:Integer] module F[N] requires evaluate(N <'),
                               (0, 'module F')):
            with self.subTest(number=number):
                resolver = self.valid(prefix+'export create F['+str(number)+'] as x')
                selected = next(iter(resolver.components.values())).symbol
                self.assertEqual(selected.node['span']['start'], prefix.index(marker))
        self.assertIn('E_SPECIALIZATION_AMBIGUOUS', self.codes(
            prefix.replace('N < 0', 'N >= 0')+'export create F[1] as x'))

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
                    document = parse_document(source, str(path))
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
        prefix = ('module A {public predicate Check(x:Integer,y:Text)=true} concept C[module M] = supports(M.Check(')
        suffix = ')) module F[module M] requires evaluate(C[M]) {} export create F[A] as x'
        for arguments in ('x=1,y="a"', 'y="a",x=1', '1,y="a"'):
            with self.subTest(arguments=arguments):
                self.valid(prefix+arguments+suffix)
        for arguments in ('wrong=1,y="a"', 'x=1,x=2', '1,x=2', 'x=1', 'y=1,x="a"'):
            with self.subTest(arguments=arguments):
                resolver = self.resolve(prefix+arguments+suffix)
                self.assertEqual({d.code for d in resolver.diagnostics}, {'E_TEMPLATE_REQUIREMENT'})
                self.assertTrue(all('requirement is false' in d.message for d in resolver.diagnostics))
        one = ('module A {public predicate Check(x:Integer)=true} concept C[module M] = supports(M.Check(')
        self.valid(one+'x=1'+suffix)
        self.assertEqual(self.codes(one+'wrong=1'+suffix), {'E_TEMPLATE_REQUIREMENT'})

    def test_guarded_full_duplicates_are_rejected_at_registration(self):
        source = ('module M[type T] {} specialize module M[Text] requires evaluate(true) {} specialize module M[Text] requires evaluate(true) {} export create M[Integer] as x')
        resolver = self.resolve(source)
        self.assertEqual({d.code for d in resolver.diagnostics}, {'E_DUPLICATE_SPECIALIZATION'})
        duplicate = resolver.diagnostics[0]
        self.assertEqual(duplicate.column, source.index('specialize', source.index('specialize')+1)+1)
        distinct = source.replace('evaluate(true)', 'evaluate(1 < 2)', 1)
        self.valid(distinct)
        self.assertEqual(self.codes(distinct.replace('M[Integer] as x', 'M[Text] as x')),
                         {'E_SPECIALIZATION_AMBIGUOUS'})

    def test_generic_conditions_are_pending_until_application(self):
        resolver = self.valid('module F[value N:Integer] requires evaluate(N > 0) {}')
        self.assertTrue(any(o.get('reason') == 'pending template requirement' for o in resolver.obligations))
        self.assertEqual(self.codes('module F[value N:Integer] requires evaluate(N > 0) {} export create F[0] as x'), {'E_TEMPLATE_REQUIREMENT'})


if __name__ == '__main__':
    unittest.main()
