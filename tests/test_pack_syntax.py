"""Variadic pack syntax (D1): accepted forms, rejected forms, CST roles, engine parity.

Rules: dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md, D1. Semantics are the
Rust resolver's; this file covers only the shared grammar and the Python CST views.
"""
import unittest

from garns import cst, native_parser as native
from garns import parser as syntax


ACCEPTED = {
    'pack formal': ('module Pairs[...Args];', ['pack_parameter']),
    'public pack formal (semantic error, not syntax)': ('module Pairs[public ...Args];', ['pack_parameter']),
    'expansion': ('module U { alias A = F[Args...]; }', ['bracket_arguments', 'pack_expansion']),
    'concatenation': ('module U { alias A = F[A..., Integer, B...]; }',
                      ['bracket_arguments', 'pack_expansion', 'pack_expansion']),
    'elementwise pattern': ('module U { alias A = F[Box[Args]...]; }',
                            ['bracket_arguments', 'pack_expansion', 'bracket_arguments']),
    'union pattern': ('module U { alias A = F[A | Args...]; }', ['bracket_arguments', 'pack_expansion']),
    'spaced ellipsis is trivia': ('module U { alias A = F[Args ...]; }', ['bracket_arguments', 'pack_expansion']),
    'pack index': ('module U { alias A = Args...[0]; }', ['pack_index']),
    'pack index in an expression': ('module F[...Args] requires evaluate(Args...[0] == 1) {}',
                                    ['pack_parameter', 'pack_index']),
    'empty application': ('module U { alias A = F[]; }', ['bracket_arguments']),
    'empty list argument': ('module U { alias A = Typed[[]]; }', ['bracket_arguments']),
    'specialization with packs': (
        'specialize[type T, value Label:Text, ...Rest] module Pairs[T, Label, Rest...] '
        '{ public alias R = Pairs[Rest...]; }',
        ['pack_parameter', 'bracket_arguments', 'pack_expansion', 'bracket_arguments', 'pack_expansion']),
    'several packs in a specialization header': (
        'specialize[...A, ...B] module F[Tuple[A...], Tuple[B...]] {}',
        ['pack_parameter', 'pack_parameter', 'bracket_arguments', 'bracket_arguments', 'pack_expansion',
         'bracket_arguments', 'pack_expansion']),
    'expansion inside an index bracket (semantic error, not syntax)': (
        'module U { alias A = xs[Args...]; }', ['bracket_arguments', 'pack_expansion']),
}

REJECTED = {
    'whitespace inside ...[': 'module U { alias A = Args... [0]; }',
    'empty formal header': 'module C[module Maker[]] {}',
    'ellipsis in call arguments': 'module U { predicate P(x:Integer) = f(x...); }',
    'ellipsis in a list literal': 'module U { alias A = [x...]; }',
    'ellipsis in an expression': 'module F requires evaluate(x... == 1) {}',
}

ROLES = {'pack_parameter', 'pack_expansion', 'pack_index', 'bracket_arguments'}


def roles(node, found):
    if node.get('node') in ROLES:
        found.append(node['node'])
    for child in node.get('children', ()):
        if 'node' in child:
            roles(child, found)
    return found


def native_available():
    try:
        native.parse_document('module M {}', 'synthetic')
        return True
    except native.NativeUnavailable:
        return False


class PackSyntaxTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.parser = syntax.make_parser()

    def python(self, source):
        return syntax.tree_document(syntax.parse_text(source, self.parser), source, 'synthetic')

    def test_accepted_forms_produce_their_roles(self):
        for label, (source, expected) in ACCEPTED.items():
            with self.subTest(label):
                self.assertEqual(roles(self.python(source)['root'], []), expected)

    def test_rejected_forms_are_parse_errors(self):
        for label, source in REJECTED.items():
            with self.subTest(label), self.assertRaises(Exception):
                self.python(source)

    @unittest.skipUnless(native_available(), 'native parser not installed')
    def test_native_parser_matches_python_on_every_form(self):
        for label, (source, _) in ACCEPTED.items():
            with self.subTest(label):
                self.assertEqual(native.parse_document(source, 'synthetic'), self.python(source))
        for label, source in REJECTED.items():
            with self.subTest(label), self.assertRaises(native.NativeSyntaxError):
                native.parse_document(source, 'synthetic')

    def test_reference_spine_exposes_pack_index_steps(self):
        document = self.python('module U { alias A = Args...[0].Item; }')
        target = next(node for node in walk(document['root']) if node.get('node') in {'path', 'postfix'})
        view = cst.reference_spine(target)
        self.assertEqual(view.name, 'Args')
        self.assertEqual([step.kind for step in view.steps], ['pack_index', 'member'])
        self.assertEqual(cst.tokens(view.steps[0].expression), ['0'])
        self.assertEqual(view.steps[1].name, 'Item')


def walk(node):
    yield node
    for child in node.get('children', ()):
        if 'node' in child:
            yield from walk(child)


if __name__ == '__main__':
    unittest.main()
