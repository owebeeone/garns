"""Variadic pack syntax (D1): accepted forms, rejected forms, CST roles, engine parity.

Rules: dev-docs/VariadicTemplates-ImplementationPlan-DRAFT.md, D1, with one entry per
grammar bullet of its acceptance section 5.1. Semantics are the Rust resolver's; this
file covers the shared grammar, the Python CST views, and the Python frontend's
fail-closed rejection of every pack role until the Rust resolver replaces it.
"""
import ast
import contextlib
import io
import json
import os
from pathlib import Path
import tempfile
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
    'spaced pack formal': ('module Pairs[... Args];', ['pack_parameter']),
    'pack index in an argument list': ('module U { alias A = F[Args...[0]]; }',
                                       ['bracket_arguments', 'pack_index']),
    'pack index on an elementwise pattern': ('module U { alias A = F[Box[Args]...[0]]; }',
                                             ['bracket_arguments', 'bracket_arguments', 'pack_index']),
    'comparison inside an expansion pattern': ('module U { alias A = F[C[N > 0]...]; }',
                                               ['bracket_arguments', 'pack_expansion', 'bracket_arguments']),
    'member path next to an expansion (unaffected)': ('module U { alias A = F[M.enabled, Args...]; }',
                                                      ['bracket_arguments', 'pack_expansion']),
    '.* wildcard (unaffected; the grammar has it only in placement paths)': (
        'deployment D {authority Zones.Eu for app.*}', []),
    'nested list literal (unaffected)': ('module U { alias A = [[1, 2]]; }', []),
    'pack not last in a primary header (semantic error, not syntax)': (
        'module F[...A, type T] {}', ['pack_parameter']),
    'two packs in a primary header (semantic error, not syntax)': (
        'module F[...A, ...B] {}', ['pack_parameter', 'pack_parameter']),
}

REJECTED = {
    'whitespace inside ...[': 'module U { alias A = Args... [0]; }',
    'empty formal header': 'module C[module Maker[]] {}',
    'ellipsis in call arguments': 'module U { predicate P(x:Integer) = f(x...); }',
    'ellipsis in a list literal': 'module U { alias A = [x...]; }',
    'ellipsis in an expression': 'module F requires evaluate(x... == 1) {}',
    'ellipsis in a record body': 'module U { record R {id:Integer ...Base} }',
}

ROLES = {'pack_parameter', 'pack_expansion', 'pack_index', 'bracket_arguments'}
PACK_ROLES = {'pack_parameter', 'pack_expansion', 'pack_index'}

# Programs that the Python frontend accepted silently before the fail-closed check
# (Gate 0 safety review, P2-4).
FRONTEND_PROGRAMS = {
    'pack index in a predicate body': 'module U { predicate P(x:Integer) = x...[0] == 1; }',
    'public pack formal': 'module F[public ...A] {}',
    'two packs in a primary header': 'module F[...A, ...B] {}',
    'pack not last in a primary header': 'module F[...A, type T] {}',
}


def roles(node, found):
    if node.get('node') in ROLES:
        found.append(node['node'])
    for child in node.get('children', ()):
        if 'node' in child:
            roles(child, found)
    return found


def native_unavailable():
    """None when the native parser loads for this grammar, otherwise the reason."""
    try:
        native.parse_document('module M {}', 'synthetic')
        return None
    except native.NativeUnavailable as error:
        return str(error)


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

    def test_native_parser_matches_python_on_every_form(self):
        reason = native_unavailable()
        if reason is not None:
            # GARNS_PARSER_ENGINE=native (garns.parser) demands the native parser, so a
            # missing or mismatched extension fails this parity test instead of skipping it.
            if os.environ.get('GARNS_PARSER_ENGINE') == 'native':
                self.fail('GARNS_PARSER_ENGINE=native, but the native parser is unavailable: '+reason)
            self.skipTest('native parser not installed: '+reason)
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

    def test_python_frontend_rejects_every_pack_role(self):
        # Until the Rust resolver replaces it, the Python frontend implements no pack
        # semantics: each pack node is one E_UNSUPPORTED_REFERENCE_CONTEXT at that node,
        # naming its role, on check, analyze and resolve_garns. Code and position are both
        # asserted, because these sources' undefined names would otherwise satisfy "a
        # positioned error" through E_NAME.
        programs = {}
        for label, (source, expected) in ACCEPTED.items():
            if PACK_ROLES & set(expected):
                programs.setdefault(source, label)
        for label, source in FRONTEND_PROGRAMS.items():
            programs.setdefault(source, label)
        with tempfile.TemporaryDirectory() as directory:
            for index, (source, label) in enumerate(programs.items()):
                with self.subTest(label):
                    path = Path(directory) / ('pack%d.garns' % index)
                    path.write_text(source, encoding='utf-8')
                    expected = sorted((node['span']['line'], node['span']['column'], node['node'])
                                      for node in walk(self.python(source)['root'])
                                      if node.get('node') in PACK_ROLES)
                    self.assertTrue(expected)
                    cache = Path(directory) / ('cache%d' % index)
                    for route, diagnostics in self.frontend_routes(path, cache):
                        codes = {code for code, _, _, _ in diagnostics}
                        self.assertNotIn('E_INTERNAL', codes, (route, diagnostics))
                        found = sorted((line, column, next((role for role in PACK_ROLES
                                                            if message.endswith(' '+role)), message))
                                       for code, line, column, message in diagnostics
                                       if code == 'E_UNSUPPORTED_REFERENCE_CONTEXT')
                        self.assertEqual(found, expected, (route, diagnostics))

    def frontend_routes(self, path, cache):
        """(route, [(code, line, column, message)]) for check, analyze and resolve_garns."""
        from garns import analyzer, validator
        from garns.resolved_graph import resolve_garns
        from garns.resolved_graph.adapter import GraphError
        for route, main in (('check', validator.main), ('analyze', analyzer.main)):
            errors = io.StringIO()
            with contextlib.redirect_stderr(errors), contextlib.redirect_stdout(io.StringIO()):
                status = main([str(path), '--diagnostic-format=jsonl', '--cache-dir', str(cache)])
            self.assertEqual(status, 1, (route, errors.getvalue()))
            records = [json.loads(line) for line in errors.getvalue().splitlines() if line.strip()]
            yield route, [(r['code'], r['location']['line'], r['location']['column'], r['message'])
                          for r in records if r.get('location')]
        with self.assertRaises(GraphError) as raised:
            resolve_garns(path)
        yield 'resolve_garns', [(d['code'], d['line'], d['column'], d['message'])
                                for d in ast.literal_eval(str(raised.exception))]


def walk(node):
    yield node
    for child in node.get('children', ()):
        if 'node' in child:
            yield from walk(child)


if __name__ == '__main__':
    unittest.main()
