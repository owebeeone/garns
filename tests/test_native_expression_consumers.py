"""Shared consumers execute native LALR CST views without rebuilding syntax."""
from copy import deepcopy
import unittest
from unittest.mock import patch

from garns.cst import boolean_chain, scalar, reference_spine, static_names, binding_parts, children
from garns.parser import make_parser, parse_text, tree_document
from garns.values import BooleanValue, IntegerValue, ListValue, ValueKind, EvaluationError, EvaluationErrorCode
from garns.values.evaluator import evaluate, expression_dependence
from garns.frontend.conditions import condition_body, evaluate_condition
from garns.frontend.expression_probe import probe_expression, ExpressionType


class NativeExpressionConsumersTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.parser = make_parser()

    def condition(self, source):
        text = 'concept C = '+source
        document = tree_document(parse_text(text, self.parser), text, 'native-expressions.garns')
        return condition_body(document['root']['children'][0])

    def expression(self, source):
        return children(scalar(self.condition('evaluate('+source+')')))[0]

    def value(self, source, lookup=lambda path: None, **kwargs):
        return evaluate(self.expression(source), lookup, **kwargs)

    def test_operator_free_native_chains_do_not_force_scalar_truthiness(self):
        for source, expected in [('42', IntegerValue(42)), ('[true,false]', ListValue(ValueKind.BOOLEAN, (BooleanValue(True), BooleanValue(False))))]:
            node = self.expression(source)
            self.assertEqual(node['node'], 'boolean_sequence')
            self.assertEqual(boolean_chain(node)[1], ())
            self.assertEqual(evaluate(node, lambda path: None), expected)
        applied = scalar(self.expression('F::<[true,false]>'))
        argument = reference_spine(applied).steps[0].arguments[0]
        self.assertEqual(argument['node'], 'argument_boolean')
        self.assertEqual(evaluate(argument, lambda path: None).element_type, ValueKind.BOOLEAN)
        self.assertEqual(probe_expression(argument, lambda node: NotImplemented).kind, ('list', ValueKind.BOOLEAN))

    def test_native_boolean_precedence_and_right_associative_implication(self):
        cases = {'true or false and false': True, 'false and true or true': True,
                 'false implies true implies false': True,
                 'true implies true implies false': False,
                 'true or false implies false': False,
                 'false implies false or false': True,
                 'not true or true and false': False,
                 '(false implies true) implies false': False}
        for source, expected in cases.items():
            with self.subTest(source=source):
                node = self.expression(source)
                original = deepcopy(node)
                self.assertEqual(evaluate(node, lambda path: None), BooleanValue(expected))
                self.assertEqual(node, original)
                self.assertEqual(probe_expression(node, lambda part: NotImplemented).kind, ValueKind.BOOLEAN)

    def test_right_associated_native_implication_does_not_use_python_recursion(self):
        def literal(flag):
            return {'node': 'true' if flag else 'false', 'children': []}
        parts = []
        for _ in range(1500):
            parts.extend((literal(True), {'node': 'boolean_operator', 'children': [
                {'token': 'KW_IMPLIES', 'text': 'implies'}]}))
        parts.append(literal(False))
        chain = {'node': 'boolean_sequence', 'children': parts}
        self.assertEqual(evaluate(chain, lambda path: None), BooleanValue(False))
        self.assertEqual(probe_expression(chain, lambda node: NotImplemented).kind, ValueKind.BOOLEAN)
        self.assertEqual(expression_dependence(chain, {}), frozenset())

    def test_249_flat_boolean_terms_do_not_consume_genuine_nesting_budget(self):
        node = self.expression(' or '.join(['false']*248+['true']))
        operands, operators = boolean_chain(node)
        self.assertEqual(len(operands), 249)
        self.assertEqual(len(operators), 248)
        self.assertEqual(len(children(node)), 497)
        self.assertTrue(all(child['node'] == 'boolean_operator' for child in children(node)[1::2]))
        self.assertEqual(evaluate(node, lambda path: None), BooleanValue(True))
        self.assertEqual(probe_expression(node, lambda part: NotImplemented).kind, ValueKind.BOOLEAN)
        pending, maximum = [(node, 1)], 0
        while pending:
            current, depth = pending.pop()
            maximum = max(maximum, depth)
            pending.extend((part, depth+1) for part in children(current))
        self.assertLess(maximum, 128)

    def test_native_short_circuit_skips_every_reference_effect(self):
        def forbidden(path):
            self.fail('unvisited reference resolved: '+repr(path))
        for source, expected in [('true or missing and hidden', True),
                ('false and missing or true', True), ('false implies missing', True),
                ('true implies false implies missing', True)]:
            with self.subTest(source=source):
                self.assertEqual(self.value(source, forbidden), BooleanValue(expected))
        seen = []
        def resolve(path):
            seen.append(path)
            return BooleanValue(False)
        self.assertEqual(self.value('true implies missing or true', resolve), BooleanValue(True))
        self.assertEqual(seen, [('missing',)])

    def test_native_pending_boolean_pass_completes_needed_independent_checks(self):
        cause = frozenset({'candidate'})
        seen = []
        def pending(path):
            seen.append(path)
            raise EvaluationError(EvaluationErrorCode.DEPENDENT, 'unbound', dependent=cause)
        for source in ['pending and (1+"x" == 0)', 'pending implies (1+"x" == 0)',
                       'pending and false or (1+"x" == 0)']:
            with self.subTest(source=source), self.assertRaises(EvaluationError) as raised:
                self.value(source, pending, can_defer=lambda tokens: tokens == cause)
            self.assertIs(raised.exception.code, EvaluationErrorCode.OPERAND_TYPE)
            self.assertEqual(raised.exception.dependent, frozenset())
        with self.assertRaises(EvaluationError) as raised:
            self.value('pending and false and hidden', pending, can_defer=lambda tokens: tokens == cause)
        self.assertIs(raised.exception.code, EvaluationErrorCode.DEPENDENT)
        self.assertNotIn(('hidden',), seen)

    def test_native_paths_preserve_member_application_call_and_index_roles(self):
        seen = []
        self.assertEqual(self.value('M.enabled', lambda path: seen.append(path) or BooleanValue(False)), BooleanValue(False))
        self.assertEqual(seen, [('M', 'enabled')])
        for source, kind in [('Store::<Integer>', 'application'), ('factory(1)', 'call'), ('items[0]', 'index')]:
            with self.subTest(source=source), self.assertRaises(EvaluationError) as raised:
                self.value(source, lambda path: self.fail('suffix was flattened into name lookup'))
            self.assertIs(raised.exception.code, EvaluationErrorCode.UNSUPPORTED)
            self.assertEqual(reference_spine(scalar(self.expression(source))).steps[-1].kind, kind)
        self.assertEqual(self.value('from', lambda path: IntegerValue(3) if path == ('from',) else None), IntegerValue(3))

    def test_native_reference_dependence_includes_only_receiver_and_actual_operands(self):
        node = self.expression('M.Make::<N>.enabled')
        references = {('M',): frozenset({'receiver'}), ('N',): frozenset({'actual'}),
                      ('unrelated',): frozenset({'other'})}
        self.assertEqual(expression_dependence(node, references), frozenset({'receiver', 'actual'}))
        self.assertEqual(expression_dependence(self.expression('1+"x"'), references), frozenset())

    def test_native_validity_checks_all_boolean_operands_without_value_computation(self):
        seen = []
        def resolve(node):
            seen.append(static_names(node))
            return ExpressionType(ValueKind.BOOLEAN)
        with patch('garns.values.evaluator.evaluate', side_effect=AssertionError('computed validity operand')):
            result = probe_expression(self.expression('false and member implies other'), resolve)
        self.assertIs(result.kind, ValueKind.BOOLEAN)
        self.assertEqual(seen, [('member',), ('other',)])
        cause = frozenset({'candidate'})
        def pending(node):
            raise EvaluationError(EvaluationErrorCode.DEPENDENT, 'pending', dependent=cause)
        for source in ['pending implies 1', 'pending and (1+"x")', 'pending or [1,"x"]']:
            with self.subTest(source=source), self.assertRaises(EvaluationError) as raised:
                probe_expression(self.expression(source), pending)
            self.assertIs(raised.exception.code, EvaluationErrorCode.OPERAND_TYPE)
            self.assertEqual(raised.exception.dependent, frozenset())

    def test_native_modes_keep_operand_raw_and_dispatch_applications_once(self):
        probes, applications = [], []
        node = self.condition('supports(Store::<Integer>) and evaluate(Ready::<1>) implies evaluate(false)')
        result = evaluate_condition(node, lookup=lambda path: self.fail('lookup'),
            supports=lambda operand: probes.append(operand) or True,
            application=lambda operand: applications.append(operand) or BooleanValue(False))
        self.assertEqual(result, BooleanValue(True))
        self.assertEqual(len(probes), 1)
        self.assertEqual(probes[0]['node'], 'boolean_sequence')
        self.assertEqual(reference_spine(scalar(probes[0])).steps[-1].kind, 'application')
        self.assertEqual(len(applications), 1)
        self.assertEqual(applications[0]['node'], 'path')
        for source in ['evaluate(true) or false', 'supports(M) implies true']:
            with self.subTest(source=source), self.assertRaises(EvaluationError) as raised:
                evaluate_condition(self.condition(source), lookup=lambda path: None,
                    supports=lambda operand: True, application=lambda operand: NotImplemented)
            self.assertIs(raised.exception.code, EvaluationErrorCode.INVALID_VALUE)

    def test_native_binding_head_is_not_interpreted_as_an_operand(self):
        node = scalar(self.expression('{Label.Value = 1+2}'))
        binding = children(node, 'binding')[0]
        target, value = binding_parts(binding)
        self.assertEqual(static_names(target), ('Label', 'Value'))
        self.assertIs(value, children(binding)[1])
        self.assertEqual(evaluate(value, lambda path: self.fail('binding label resolved')), IntegerValue(3))
        self.assertIs(probe_expression(value, lambda part: NotImplemented).kind, ValueKind.INTEGER)


if __name__ == '__main__':
    unittest.main()
