from __future__ import annotations

import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from lark.exceptions import GrammarError

ROOT = Path(__file__).resolve().parents[1]
TOOL = ROOT / "garns"
from garns import parser as v


class GrammarTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.parser = v.make_parser()

    def parse(self, source):
        return v.parse_text(source, self.parser)

    def test_synthetic_fixtures_and_delimiter_mutants(self):
        fixtures = sorted((ROOT / "tests/fixtures").glob("*.garns"))
        self.assertGreater(len(fixtures), 0)
        for path in fixtures:
            source = path.read_text()
            with self.subTest(file=path.name, kind="positive"):
                self.parse(source)
            with self.subTest(file=path.name, kind="missing delimiter"):
                at = source.rfind("}")
                self.assertGreaterEqual(at, 0)
                with self.assertRaises(v.ValidationError):
                    self.parse(source[:at] + source[at + 1:])

    def test_positive_syntax_independent_of_meaning(self):
        # These deliberately unresolved/illegal semantic references must parse.
        cases = [
            'import "missing.garns" as P select {export Unknown as Renamed}\nexport Renamed',
            'export module M inherits Missing::<Base> { public override record R { x: Unknown } }',
            'module M { public operation op(x: optional identity::<Missing>) { authority { denied } effects { remove Unknown } } }',
            'module M { public type U = identity::<A> | identity::<B> public type X = optional::<identity::<A> | identity::<B>> }',
            'module M { public record R { x: list::<optional::<identity::<A>>> y: optional set::<T> } }',
            'module M { public predicate P() = a < b and c >= d }',
            'module M { public predicate P() = exists X x where x.a and x.b or x.c }',
            'module M { public predicate P() = (exists X x where x.a) and b }',
            'module M { public operation op() { effects { if a { set x {v=1} } else { remove x } } } }',
            'export world W { public create Missing as selected durability durable writers governed publication strong }',
        ]
        for source in cases:
            with self.subTest(source=source):
                self.parse(source)

    def test_specialization_and_family_syntax(self):
        self.parse('module F<type T>; specialize<type V> module F::<list::<V>> {} specialize module F::<Text> {} module C<module Maker<type X,type Y>:Surface::<X>.Surface> {}')
        for source in ['specialize module F<Text>;', 'specialize<type> module F<Text> {}',
                       'module C<module Maker<>> {}']:
            with self.assertRaises(v.ValidationError):
                self.parse(source)

    def test_source_view_dependencies_and_join_boundaries(self):
        source = ('module A {public source Registry of Shape {key(id)} '
                  'protected contextual view Available of Choice {key(id); '
                  'depends {Registry; Config; Caller;} authority {Caller.allowed} '
                  'select {from Registry as item join Config as config on item.id == config.id '
                  'where config.enabled show id=item.id,name=item.name}} '
                  'public query list() {depends {Available} select {Available order row.id}}}')
        tree = self.parse(source)
        self.assertEqual(len(list(tree.find_data('source_decl'))), 1)
        self.assertEqual(len(list(tree.find_data('view_decl'))), 1)
        self.assertEqual(len(list(tree.find_data('join_clause'))), 1)
        self.assertEqual(len(list(tree.find_data('depends_clause'))), 2)
        # Missing keys, incomplete joins, arbitrary provider code and storage knobs refuse.
        for invalid in [
            'module A {source S of Shape {}}',
            'module A {source S of Shape {key()}}',
            'module A {source S of Shape {key(id) memory}}',
            'module A {source S of Shape {key(id) provider {anything}}}',
            'module A {view V of Shape {key(id) select {from S join R on a == b}}}',
            'module A {view V of Shape {key(id) select {from S join R as r}}}',
            'module A {view V of Shape {key(id) depends {} select {from S}}}',
            'module A {view V of Shape {key(id) depends {S, R} select {from S}}}',
            'module A {contextual source S of Shape {key(id)}}',
        ]:
            with self.subTest(source=invalid):
                with self.assertRaises(v.ValidationError):
                    self.parse(invalid)

    def test_typed_host_requirements_and_bound_protocol_receipts(self):
        self.parse('module A {requires value seed:Seed requires task Work(value:Text) '
                   'unique_active(value) public operation run() {effects {'
                   'let task=enqueue Work {value="x"}; let cancelled=cancel Queue {job="x"}; '
                   'let submitted=submit Queue {job="x"}; '
                   'let receipt=once (seed) {remove Row}} returns {receipt}}}')
        for source in ['module A {requires value seed}',
                       'module A {requires task Work(value)}']:
            with self.assertRaises(v.ValidationError):
                self.parse(source)

    def test_negative_syntax(self):
        cases = [
            'module M { surprise Whatever {} }',
            'module M { public operation f( {} }',
            'module M { public private record R {} }',
            'publicmoduleM {}',
            'module M { public type T = identity<> }',
            'module M { public type T = list<A,> }',
            'module M { public type T = list::<A }',
            'module M { public type T = optional }',
            'module M { public type T = optional A | B }',
            'module M { public operation f(a: A b: B) {} }',
            'module M { public operation f(a: A,) {} }',
            'import "x" select {A}',
            'import "x" as P select {A,}',
            'export', 'export module', 'export record R {}',
            'module M inherits {}', 'module M inherits Base, {}',
            'module M { public predicate P() = a + }',
            'module M { public predicate P() = a b }',
            'module M { public predicate P() = a + + b }',
            'module M { public predicate P() = [a b] }',
            'module M { public predicate P() = "unterminated }',
            'module M { public predicate P() = "bad\\q" }',
            'module M { public predicate P() = "raw\nnewline" }',
            'module M { public operation f() { effects { unknown block {} } } }',
            'module M { public coordination C for J { claim { magically do anything } } }',
            'module M {} trailing',
        ]
        for source in cases:
            with self.subTest(source=source):
                with self.assertRaises(v.ValidationError):
                    self.parse(source)

    def test_precedence_and_spans(self):
        source = 'module M { public predicate P() = a + b * c == d and e or f implies g ? h : i }'
        tree = self.parse(source)
        conditional = next(tree.find_data('conditional'))
        chain = conditional.children[0]
        self.assertEqual(chain.data, 'boolean_sequence')
        comparison = chain.children[0]
        self.assertEqual(comparison.data, 'comparison')
        operators = [str(part.children[0]) for part in chain.children
                     if getattr(part, 'data', None) == 'boolean_operator']
        self.assertEqual(operators, ['and','or','implies'])
        addition = comparison.children[0]
        self.assertEqual(addition.data, 'sum')
        self.assertEqual(addition.children[2].data, 'product')
        document = v.tree_document(tree, source, 'test.garns')
        self.assertEqual(document['root']['span']['end'], len(source))
        def visit(node):
            span = node['span']
            self.assertLessEqual(0, span['start'])
            self.assertLessEqual(span['start'], span['end'])
            self.assertLessEqual(span['end'], len(source))
            if 'token' in node:
                self.assertEqual(source[span['start']:span['end']], node['text'])
            else:
                for child in node['children']:
                    visit(child)
        visit(document['root'])

    def test_comments_docs_strings_and_division(self):
        source = 'module M { // ordinary comment with }\n/// retained documentation\npublic predicate P() = "// \\\" ///" == "x"\n/// next declaration\npublic predicate Q() = 8 / 2 }'
        tree = self.parse(source)
        docs = list(tree.scan_values(lambda x: isinstance(x, v.Token) and x.type == 'DOC'))
        self.assertEqual([str(x) for x in docs], ['/// retained documentation', '/// next declaration'])
        self.assertEqual(docs[0].line, 2)
        self.assertEqual(len(list(tree.find_data('declaration'))), 2)
        self.assertEqual(len(list(tree.find_data('product'))), 1)

    def test_not_binds_below_comparison(self):
        tree = self.parse('module M { public predicate P() = not a == b and c }')
        negation = next(tree.find_data('not_expr'))
        self.assertEqual(negation.children[1].data, 'comparison')

    def test_quantifier_scope(self):
        tree = self.parse('module M { public predicate P() = exists X x where a and b or c }')
        exists = next(tree.find_data('exists_expr'))
        self.assertEqual(exists.children[-1].data, 'boolean_sequence')
        self.assertEqual([str(n.children[0]) for n in exists.find_data('boolean_operator')], ['and','or'])

    def test_ambiguity_is_an_error(self):
        with self.assertRaisesRegex(GrammarError, 'Reduce/Reduce collision'):
            v.make_parser('start: a | b\na: "x"\nb: "x"')

    def test_eof_diagnostic(self):
        source = 'module M {\n'
        with self.assertRaises(v.ValidationError) as context:
            self.parse(source)
        self.assertEqual((context.exception.line, context.exception.column), (2, 1))


class CliTests(unittest.TestCase):
    def run_cli(self, *args):
        return subprocess.run([sys.executable, str(TOOL / 'parser.py'), *map(str, args)],
                              capture_output=True, text=True)

    def test_supported_module_entry_point(self):
        path = ROOT / "tests/fixtures/catalogue.garns"
        result = subprocess.run(
            [sys.executable, "-m", "garns", str(path), "--dump-tree"],
            cwd=ROOT, capture_output=True, text=True,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        document = json.loads(result.stdout)
        self.assertEqual(document["schema"], "garns.cst.v2")
        self.assertEqual(document["file"], str(path))

    def test_crlf_and_unicode_offsets_preserved(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'unicode.garns'
            source = 'module M {\r\npublic predicate P() = "cafÃ©" == "cafÃ©"\r\n}\r\n'
            data = source.encode('utf-8')
            path.write_bytes(data)
            result = self.run_cli(path, '--dump-tree')
            self.assertEqual(result.returncode, 0, result.stderr)
            tree = json.loads(result.stdout)
            self.assertEqual(tree['source_sha256'], hashlib.sha256(data).hexdigest())
            self.assertEqual(tree['root']['span']['end'], len(source))
            self.assertEqual(tree['root']['span']['end_line'], 4)

    def test_cli_directory_tree_and_errors(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'unrelated-name.garns'
            path.write_text('module Arbitrary { public record Item { value: Text } }')
            result = self.run_cli(directory, '--dump-tree')
            self.assertEqual(result.returncode, 0, result.stderr)
            tree = json.loads(result.stdout)
            self.assertEqual(tree['file'], str(path))
            self.assertEqual(tree['schema'], 'garns.cst.v2')
            path.write_text('module Broken {\nunknown stuff\n}')
            result = self.run_cli(path)
            self.assertEqual(result.returncode, 1)
            self.assertIn(f'{path}:2:1:', result.stderr)
            self.assertIn('^', result.stderr)
            path.write_text(' ' * 300_000 + 'module LargerSource {}')
            self.assertEqual(self.run_cli(path).returncode, 0)
            self.assertEqual(self.run_cli(path, '--timeout', '0.000001').returncode, 2)
            self.assertEqual(self.run_cli(Path(directory) / 'missing').returncode, 2)
            path.unlink()
            self.assertEqual(self.run_cli(directory).returncode, 2)


if __name__ == '__main__':
    unittest.main()
