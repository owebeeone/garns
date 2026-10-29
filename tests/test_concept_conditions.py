"""Shared condition-service contracts with positioned, parser-authored CST."""
import unittest

from garns.cst import scalar, reference_spine
from garns.parser import make_parser, parse_text, tree_document
from garns.frontend.conditions import (
    LOCAL, FAMILY, condition_body, evaluate_condition, validate_clauses, check_clauses,
)
from garns.values import BooleanValue, IntegerValue, StringValue, EvaluationError, EvaluationErrorCode


class ClauseError(Exception):
    def __init__(self, message, node):
        super().__init__(message)
        self.node = node


def fail_clause(message, node):
    raise ClauseError(message, node)


class ConceptConditionsTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.parser = make_parser()

    def declaration(self, source):
        return tree_document(parse_text(source, self.parser), source, "synthetic.garns")["root"]["children"][0]

    def condition(self, expression):
        return condition_body(self.declaration("concept C = " + expression))

    def evaluate(self, expression, *, lookup=None, supports=None, application=None):
        def unexpected(*args):
            self.fail("unexpected resolver callback: " + repr(args))
        return evaluate_condition(self.condition(expression), lookup=lookup or unexpected,
                                  supports=supports or unexpected, application=application or unexpected)

    def test_modes_are_required_even_on_unvisited_boolean_branch(self):
        for expression in ["true", "M.enabled", "not false", "evaluate(true) or false"]:
            with self.subTest(expression=expression), self.assertRaises(EvaluationError) as raised:
                self.evaluate(expression)
            self.assertEqual(raised.exception.code, EvaluationErrorCode.INVALID_VALUE)
            self.assertIsNotNone(raised.exception.origin)

    def test_supports_false_value_is_distinct_from_evaluated_false(self):
        probes = []
        def probe(node):
            probes.append(node)
            return True  # A valid reference whose constant payload is false.
        self.assertEqual(self.evaluate("supports(enabled)", supports=probe), BooleanValue(True))
        self.assertEqual(scalar(probes[0])["node"], "path")
        self.assertEqual(self.evaluate("evaluate(enabled)", lookup=lambda path: BooleanValue(False)), BooleanValue(False))
        self.assertEqual(self.evaluate("supports(enabled) and evaluate(enabled)", supports=probe,
                                       lookup=lambda path: BooleanValue(False)), BooleanValue(False))

    def test_supports_preserves_unevaluated_call_and_application(self):
        probes = []
        for expression, expected in [("supports(factory(unknown))", "call"),
                                     ("supports(Store::<list::<Text>>)", "application")]:
            with self.subTest(expression=expression):
                result = self.evaluate(expression, supports=lambda node: probes.append(node) or True)
                self.assertEqual(result, BooleanValue(True))
                self.assertEqual(reference_spine(scalar(probes[-1])).steps[-1].kind, expected)
                self.assertIn("span", probes[-1])

    def test_evaluate_requires_boolean_without_truthiness(self):
        for value in [IntegerValue(0), IntegerValue(1), StringValue("true")]:
            with self.subTest(value=value), self.assertRaises(EvaluationError) as raised:
                self.evaluate("evaluate(value)", lookup=lambda path: value)
            self.assertEqual(raised.exception.code, EvaluationErrorCode.OPERAND_TYPE)
        for literal in ["0", "1", '"true"']:
            with self.subTest(literal=literal), self.assertRaises(EvaluationError):
                self.evaluate("evaluate(" + literal + ")")

    def test_probe_return_contract_is_strict(self):
        for value in [True, False, BooleanValue(True), BooleanValue(False)]:
            with self.subTest(value=value):
                result = self.evaluate("supports(name)", supports=lambda node: value)
                self.assertIsInstance(result, BooleanValue)
        for value in [0, 1, "true", IntegerValue(1)]:
            with self.subTest(value=value), self.assertRaises(EvaluationError) as raised:
                self.evaluate("supports(name)", supports=lambda node: value)
            self.assertEqual(raised.exception.code, EvaluationErrorCode.OPERAND_TYPE)
        with self.assertRaises(EvaluationError) as raised:
            self.evaluate("supports(name)", supports=lambda node: None)
        self.assertEqual(raised.exception.code, EvaluationErrorCode.DEPENDENT)

    def test_boolean_composition_shortcircuits_all_resolver_callbacks(self):
        for expression in ["evaluate(true) or supports(missing)",
                           "evaluate(false) and evaluate(missing)",
                           "evaluate(true) or evaluate(Other::<Text>)",
                           "supports(missing) and evaluate(Other::<Text>)"]:
            with self.subTest(expression=expression):
                result = self.evaluate(expression, supports=lambda node: False)
                self.assertEqual(result, BooleanValue(" or " in expression))
        self.assertEqual(self.evaluate("not (evaluate(1 < 2) and evaluate(3 >= 0))"), BooleanValue(False))

    def test_application_callback_preserves_ast_and_false_result(self):
        calls = []
        def application(node):
            calls.append(node)
            return BooleanValue(False)
        self.assertEqual(self.evaluate("evaluate(Eligible::<list::<Text>>)", application=application), BooleanValue(False))
        self.assertEqual(len(calls), 1)
        self.assertEqual(calls[0]["node"], "path")
        self.assertEqual(reference_spine(calls[0]).steps[-1].kind, "application")
        self.assertEqual(self.evaluate("evaluate(M.enabled)", application=application), BooleanValue(False))
        self.assertEqual(calls[-1]["node"], "path")

    def test_family_and_local_checks_are_scheduled_independently(self):
        syntax = self.declaration("module F<type T> requires all evaluate(true) requires evaluate(false) {}")
        seen = []
        def evaluate(node):
            seen.append(node)
            return evaluate_condition(node, lookup=lambda path: self.fail("lookup"),
                                      supports=lambda node: self.fail("probe"), application=lambda node: self.fail("application"))
        self.assertIs(check_clauses(syntax, family=True, evaluate=evaluate, error=fail_clause), True)
        self.assertIs(check_clauses(syntax, family=False, evaluate=evaluate, error=fail_clause), False)
        self.assertEqual(len(seen), 2)
        self.assertNotEqual(seen[0]["span"], seen[1]["span"])
        empty = self.declaration("module F {}")
        self.assertIs(check_clauses(empty, family=True, evaluate=lambda node: self.fail("absent guard"), error=fail_clause), True)
        self.assertIs(check_clauses(syntax, family=False, evaluate=lambda node: None, error=fail_clause), None)
        with self.assertRaisesRegex(ClauseError, "must evaluate to Boolean"):
            check_clauses(syntax, family=False, evaluate=lambda node: IntegerValue(1), error=fail_clause)

    def test_duplicate_and_specialization_family_errors_are_positioned(self):
        for phrase, role in [("requires evaluate(true)", LOCAL), ("requires all evaluate(true)", FAMILY)]:
            with self.subTest(role=role):
                syntax = self.declaration("module F " + phrase + "\n " + phrase + " {}")
                with self.assertRaises(ClauseError) as raised:
                    validate_clauses(syntax, specialization=False, error=fail_clause)
                self.assertEqual(raised.exception.node["node"], role)
                self.assertEqual(raised.exception.node["span"]["line"], 2)
        syntax = self.declaration("specialize module F::<Text> requires all evaluate(true) {}")
        with self.assertRaisesRegex(ClauseError, "only on a primary") as raised:
            validate_clauses(syntax, specialization=True, error=fail_clause)
        self.assertEqual(raised.exception.node["node"], FAMILY)
        validate_clauses(self.declaration("module F requires all evaluate(true) requires evaluate(true) {}"),
                         specialization=False, error=fail_clause)
        validate_clauses(self.declaration("specialize module F::<Text> requires evaluate(true) {}"),
                         specialization=True, error=fail_clause)


if __name__ == "__main__":
    unittest.main()
