"""Promoted bindings consume authored deterministic CST spines directly."""
from pathlib import Path
import unittest
from garns.parser import parse_document
from garns.frontend.resolver import Resolver
from garns.frontend.substitution_context import depends_on
from garns.cst import children

class NativeTemplateTests(unittest.TestCase):
    def resolve(self, source):
        path = Path("native-templates.garns").resolve()
        document = parse_document(source, str(path))
        resolver = Resolver({path: document})
        resolver.run()
        return resolver

    def valid(self, source):
        result = self.resolve(source)
        self.assertEqual([(error.code, error.message) for error in result.diagnostics], [])
        return result

    def test_applied_type_and_boolean_list(self):
        self.valid('module Box<type T> {} export create Box::<list::<Integer>> as x')
        self.valid('module Box<value Bs:list::<Boolean>> {} export create Box::<[true,false]> as x')

    def test_named_concept_forwarding_and_selection(self):
        self.valid('concept Positive<value N:Integer> = evaluate(N > 0) '
                   'module M<value N:Integer> requires evaluate(Positive::<N>) {} '
                   'export create M::<2> as x')
        self.valid('concept C<value N:Integer> = evaluate(false) '
                   'specialize concept C::<1> = evaluate(true) '
                   'module M requires evaluate(C::<1>) {} export create M as x')
        self.valid('concept C<type T> = evaluate(false) '
                   'specialize<type T> concept C::<list::<T>> = evaluate(true) '
                   'module M requires evaluate(C::<list::<Integer>>) {} export create M as x')

    def test_local_and_family_guard_eligibility(self):
        base = 'module F<value N:Integer> requires evaluate(N > 0) {} '
        self.valid(base+'specialize module F::<0> {} export create F::<0> as x')
        result = self.resolve(base+'export create F::<0> as x')
        self.assertIn('E_TEMPLATE_REQUIREMENT', {error.code for error in result.diagnostics})
        result = self.resolve('module F<value N:Integer> requires all evaluate(N > 0) {} '
                              'specialize module F::<0> {} export create F::<0> as x')
        self.assertIn('E_TEMPLATE_REQUIREMENT', {error.code for error in result.diagnostics})

    def test_default_captured_concepts_and_transparent_alias(self):
        self.valid('module Box<type T> {} alias Applied=Box::<Integer>; export create Applied as x')
        self.valid('concept Positive<value N:Integer=1> = evaluate(N > 0) '
                   'module M<value B:Boolean>{} export create M::<Positive> as x')
        self.valid('module Outer<value N:Integer> { '
                   'concept C<value M:Integer=N> = evaluate(M == N) '
                   'public create Inner::<C> as child } '
                   'module Inner<value B:Boolean> {} export create Outer::<2> as x')

    def test_independent_error_survives_dependent_support_failure(self):
        prefix = ('module Empty {} concept Check<module M> = ')
        suffix = (' module Box<module M> requires evaluate(Check::<M>) {} '
                  'export create Box::<Empty> as x')
        dependent = self.resolve(prefix+'supports(M.Missing)'+suffix)
        self.assertEqual({error.code for error in dependent.diagnostics}, {'E_TEMPLATE_REQUIREMENT'})
        for expression in ('M.Missing+Unknown', 'Unknown+M.Missing'):
            result = self.resolve(prefix+'supports('+expression+')'+suffix)
            self.assertIn('E_NAME', {error.code for error in result.diagnostics})

    def test_type_context_admits_types_and_rejects_runtime_forms(self):
        self.valid('module M { type One=Integer type Choice=Integer | Text '
                   'type Maybe=optional::<Integer> record Shape { item:Integer } }')
        self.valid('module M<type T> {} export create M::<{}> as x')
        for expression in ('1', 'true', '"text"', '1+2', 'length("text")', '[1][0]'):
            with self.subTest(expression=expression):
                result = self.resolve('module M {record R {field:'+expression+'}}')
                self.assertTrue({'E_TYPE_FORM', 'E_CONSTRAINT_FORM'} &
                                {error.code for error in result.diagnostics})

    def test_dependencies_include_actuals_and_not_member_or_argument_labels(self):
        for expression, dependent in (('Fixed.T', False), ('Fixed::<T>', True),
                                      ('Fixed(T)', True), ('Fixed[T]', True),
                                      ('Fixed(T=1)', False), ('T.member', True),
                                      ('Fixed::<Other.T>', False)):
            with self.subTest(expression=expression):
                root = parse_document('alias Example='+expression+';', 'synthetic')['root']
                self.assertEqual(depends_on(root, {'T'}), dependent)
