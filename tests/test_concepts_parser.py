from __future__ import annotations

import unittest

from lark import Tree
from garns.parser import ValidationError, make_parser, parse_text, tree_document


class ConceptsParserTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.parser = make_parser()

    def parse(self, source):
        return parse_text(source, self.parser)

    def test_all_primary_and_specialization_headers(self):
        families = [
            ("module", "{}"), ("world", "{}"), ("build", "{}"),
            ("deployment", "extends Base {}"), ("type", "= Integer requires $ >= 0"),
            ("intent", "= Integer requires $ >= 0 subset {1} {existence governed}"),
            ("record", "conforms Shape {}"), ("trait", "{}"), ("value", "= Integer"),
            ("recipe read", "{}"), ("recipe mutate", "{}"), ("profile", "{}"),
            ("alias", "= Other::<T>"), ("concept", "= evaluate(true)"),
        ]
        for kind, tail in families:
            with self.subTest(kind=kind, form="primary"):
                source = f"{kind} F<type T> requires all evaluate(true) requires supports(T.Key) {tail}"
                tree = self.parse(source if kind in {"world", "build", "deployment"} else f"module Outer {{ {source} }}")
                self.assertEqual(len(list(tree.find_data("template_requires_clause"))), 1)
                self.assertEqual(len(list(tree.find_data("template_requires_all_clause"))), 1)
            for header in [f"specialize {kind} F::<Text>", f"specialize<type T> {kind} F::<list::<T>>"]:
                with self.subTest(kind=kind, header=header):
                    tree = self.parse(f"module Outer {{ {header} requires evaluate(true) {tail} }}")
                    self.assertEqual(len(list(tree.find_data("specialization_decl"))), 1)

    def test_explicit_modes_and_applications(self):
        source = ('concept Enabled<module M> = supports(M.enabled) and not evaluate(M.enabled) or evaluate(Other::<list::<Text>>) module F<type T> requires supports(M.Store::<list::<T>>.check(T)) and evaluate((1 < 2) and (3 >= 0)) {}')
        tree = self.parse(source)
        self.assertEqual(len(list(tree.find_data("supports_expr"))), 2)
        self.assertEqual(len(list(tree.find_data("evaluate_expr"))), 3)
        self.assertFalse(list(tree.find_data("applied_reference")))
        self.assertTrue(list(tree.find_data("postfix_part")))
        self.parse('concept Calls = supports(f(Text)) and supports(A::<B>.f(1))')

    def test_guard_roles_are_direct_positioned_children(self):
        source = "module F<value N:Integer>\n requires all evaluate(N >= 0)\n requires evaluate(N > 0) {}"
        tree = self.parse(source)
        decl = tree.children[0]
        guards = [c for c in decl.children if isinstance(c, Tree) and str(c.data).startswith("template_requires")]
        self.assertEqual([str(g.data) for g in guards], ["template_requires_all_clause", "template_requires_clause"])
        document = tree_document(tree, source, "synthetic.garns")
        encoded = document["root"]["children"][0]["children"]
        clauses = [c for c in encoded if c.get("node", "").startswith("template_requires")]
        for clause, line in zip(clauses, [2, 3]):
            span = clause["span"]
            self.assertEqual((span["line"], span["column"]), (line, 2))
            self.assertTrue(source[span["start"]:span["end"]].startswith("requires"))

    def test_boolean_aliases_and_nested_template_arguments_are_literals(self):
        for literal in ["true", "false"]:
            with self.subTest(literal=literal):
                source = ("module A<public value enabled:Boolean> {} module F<module M> {} "
                          f"export create F::<A::<{literal}>> as x "
                          f"module M {{public alias enabled={literal};}}")
                tree = self.parse(source)
                self.assertEqual(len(list(tree.find_data(literal))), 2)
                self.assertFalse(any(str(token) == literal for reference in tree.find_data("type_ref")
                                     for token in reference.scan_values(lambda item: getattr(item, "type", None) == "TYPE_NAME")))
        # Literal prefixes remain ordinary names.
        self.parse("module M {type T = falsehood alias enabled=trueValue}")

    def test_applied_member_positions_and_call_arguments(self):
        source = 'concept C = supports(A::<B>.member.call(value=1))'
        tree = self.parse(source)
        document = tree_document(tree, source, "synthetic.garns")
        def visit(node):
            span = node["span"]
            if "token" in node:
                self.assertEqual(source[span["start"]:span["end"]], node["text"])
            if node.get("node") == "path" and source[span["start"]:span["end"]].startswith("A::<"):
                self.assertEqual(source[span["start"]:span["end"]], "A::<B>.member.call(value=1)")
            for child in node.get("children", []):
                visit(child)
        visit(document["root"])
        self.assertEqual(len(list(tree.find_data("argument"))), 1)

    def test_semantic_invalid_headers_remain_available_to_resolution(self):
        # The resolver owns repeated-clause and primary-only diagnostics.
        tree = self.parse('specialize concept C::<Text> requires all evaluate(true) = evaluate(false)')
        self.assertEqual(len(list(tree.find_data("template_requires_all_clause"))), 1)
        self.parse("concept C requires evaluate(true) requires evaluate(false) = evaluate(true)")
        self.parse("module F requires evaluate(true) requires all evaluate(true) requires all evaluate(false) {}")

    def test_old_predicates_host_requirements_and_target_naming(self):
        tree = self.parse("module M {type T = Integer requires $ >= 0 intent I = Integer requires $ > 0 "
                          "requires value seed:Integer predicate p() = x < y and not false "
                          "resource R target_name Naming {} create Other as c target_scope Naming}")
        self.assertEqual(len(list(tree.find_data("template_requires_clause"))), 0)
        self.assertEqual(len(list(tree.find_data("host_requirement"))), 1)
        self.assertEqual(len(list(tree.find_data("target_name_clause"))), 1)
        self.assertEqual(len(list(tree.find_data("target_scope_clause"))), 1)

    def test_soft_field_names_keep_keyword_spelling_and_modifier_boundary(self):
        source = 'module M{record R{id:Integer key:Text domain:Text type:Text increment:Integer function:Text}}'
        tree = self.parse(source)
        names = [str(field.children[0].children[0]) for field in tree.find_data('field_decl')]
        self.assertEqual(names, ['id','key','domain','type','increment','function'])
        self.parse('module M{record R{id:Integer key // ordinary trivia\n :Text}}')

    def test_field_name_role_preserves_optional_and_anonymous_rule_tokens(self):
        tree = self.parse('module M{record R{x:optional::<Text> y:optional Text rule:x==x rule:y==y}}')
        self.assertEqual(len(list(tree.find_data('optional_generic'))),1)
        self.assertEqual(len(list(tree.find_data('prefix_optional'))),1)
        self.assertEqual(len(list(tree.find_data('rule_decl'))),2)
        self.assertEqual(len(list(tree.find_data('field_decl'))),2)

    def test_malformed_modes_and_explicit_application_boundary(self):
        for source in ["concept C = supports()", "concept C = evaluate()", "concept C = supports(A, B)",
                       "module F<type T> requires all", "concept C = evaluate(A<>)"]:
            with self.subTest(source=source), self.assertRaises(ValidationError) as error:
                self.parse(source)
            self.assertGreaterEqual(error.exception.line, 1)
            self.assertGreaterEqual(error.exception.column, 1)
        # The explicit application marker separates the former two parses.
        comparison = self.parse("concept C = evaluate(A<B>-C)")
        self.assertFalse(list(comparison.find_data("type_arguments")))
        application = self.parse("concept C = evaluate(A::<B>-C)")
        self.assertEqual(len(list(application.find_data("type_arguments"))), 1)
        self.parse('concept C = evaluate((A::<B>) - C)')
        self.parse("concept C = evaluate((A < B) > (-C))")


if __name__ == "__main__":
    unittest.main()
