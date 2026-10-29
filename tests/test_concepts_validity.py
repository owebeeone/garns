"""Gate A State counterexamples through the promoted resolver."""
import unittest
from unittest.mock import patch

from tests import test_concepts as fixtures


class PromotedValidityTests(unittest.TestCase):
    setUpClass = classmethod(fixtures.ConceptsTests.setUpClass.__func__)
    resolve = fixtures.ConceptsTests.resolve
    valid = fixtures.ConceptsTests.valid
    codes = fixtures.ConceptsTests.codes

    def test_type_entities_are_not_primitive_values(self):
        for operand in ('Integer+1', 'not Boolean', 'Text+"x"'):
            with self.subTest(operand=operand):
                resolver = self.resolve('module F<type T> requires supports('+operand+
                                        ') {} export create F<Text> as x')
                self.assertEqual({d.code for d in resolver.diagnostics}, {'E_CONSTANT_OPERAND_TYPE'})
                self.assertTrue(all(d.line == 1 and d.column > 1 for d in resolver.diagnostics))
                self.assertFalse(resolver.components)
        for operand in ('Integer', 'Boolean', 'Text', '1+1', 'not false', '"a"+"b"'):
            with self.subTest(operand=operand):
                self.valid('module F<type T> requires supports('+operand+
                           ') {} export create F<Text> as x')
        self.valid('module P {public predicate Check(x:Integer)=true} '
                   'module F<module M> requires supports(M.Check(1) and true) {} '
                   'export create F<P> as x')
    def test_closed_invalid_operands_are_hard(self):
        for operand in ('1+"x"', 'not 1', '1 and 2', '1<"x"'):
            with self.subTest(operand=operand):
                resolver = self.resolve('module F<type T> requires supports('+operand+
                                        ') {} export create F<Text> as x')
                self.assertEqual({d.code for d in resolver.diagnostics}, {'E_CONSTANT_OPERAND_TYPE'})
                self.assertFalse(resolver.components)

    def test_division_probe_does_not_compute(self):
        with patch('garns.values.evaluator._evaluate', side_effect=AssertionError('computed operand')):
            self.valid('module F<type T> requires supports(1/0) {} export create F<Text> as x')
        self.assertEqual(self.codes('module F<type T> requires evaluate(1/0) {} '
                                   'export create F<Text> as x'), {'E_CONSTANT_UNSUPPORTED'})

    def test_dependent_invalid_expression_falls_back(self):
        for operand in ('M.enabled+"x"', 'not M.enabled', 'M.enabled and true', 'M.enabled<"x"'):
            with self.subTest(operand=operand):
                resolver = self.valid('module P {public alias enabled=(1);} module F<module M> {} '
                    'specialize<module M> module F<M> requires supports('+operand+') {} '
                    'export create F<P> as x')
                self.assertTrue(resolver.candidate_rejections)
                chosen = next(iter(resolver.components.values()))
                self.assertEqual(chosen.symbol.node['node'], 'module_decl')


if __name__ == '__main__':
    unittest.main()
