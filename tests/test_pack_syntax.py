"""Variadic syntax and public native route tests."""
import contextlib
import io
import json
from pathlib import Path
import tempfile
import unittest

from garns import cst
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


class PackSyntaxTests(unittest.TestCase):
    def document(self, source):
        return syntax.parse_document(source, "synthetic")

    def test_accepted_forms_produce_their_roles(self):
        for label, (source, expected) in ACCEPTED.items():
            with self.subTest(label):
                self.assertEqual(roles(self.document(source)['root'], []), expected)

    def test_rejected_forms_are_parse_errors(self):
        for label, source in REJECTED.items():
            with self.subTest(label), self.assertRaises(syntax.ValidationError):
                self.document(source)

    def test_reference_spine_exposes_pack_index_steps(self):
        document = self.document('module U { alias A = Args...[0].Item; }')
        target = next(node for node in walk(document['root']) if node.get('node') in {'path', 'postfix'})
        view = cst.reference_spine(target)
        self.assertEqual(view.name, 'Args')
        self.assertEqual([step.kind for step in view.steps], ['pack_index', 'member'])
        self.assertEqual(cst.tokens(view.steps[0].expression), ['0'])
        self.assertEqual(view.steps[1].name, 'Item')

    def test_invalid_pack_programs_are_diagnosed(self):
        from garns._snapshot import snapshots
        for label, source in FRONTEND_PROGRAMS.items():
            with self.subTest(label=label):
                report = snapshots({"synthetic": self.document(source)}).check()
                self.assertFalse(report['passed'])
                self.assertNotIn('E_INTERNAL', {d['code'] for d in report['diagnostics']})

    def test_variadic_public_routes(self):
        from garns import analyzer, validator
        from garns.resolved_graph import resolve_garns
        source = ('module Data[...Ts] { public record R {id:Ts...[0]} } '
                  'world App {create Data[Integer,Text] as d} '
                  'create App as app build mainBuild {world app}')
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "main.garns"
            path.write_text(source)
            for main in (validator.main, analyzer.main):
                out = io.StringIO()
                with contextlib.redirect_stdout(out), contextlib.redirect_stderr(io.StringIO()):
                    status = main([str(path), "--json", "--cache-dir", directory])
                report = json.loads(out.getvalue())
                self.assertEqual(status, 0, report["diagnostics"])
            field = resolve_garns(path).world("App").find(("d", "R", "id"))
            self.assertEqual(field.declared_type.name, "Integer")


def walk(node):
    yield node
    for child in node.get('children', ()):
        if 'node' in child:
            yield from walk(child)


if __name__ == '__main__':
    unittest.main()
