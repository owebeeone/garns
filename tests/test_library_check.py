"""Phase 3. Only native language services may be used here."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

import _garns_native as native

HERE = Path(__file__).resolve().parent


def check(source, **options):
    snapshot = native.parse_application_documents([('main.garns', source)])
    return snapshot.check(**options)


def named(report, name):
    return next(d for d in report['declarations'] if d['name'] == name)


def codes(report):
    return [d['code'] for d in report['diagnostics']]


class LibraryCheck(unittest.TestCase):
    def command(self, path, *options):
        return subprocess.run([sys.executable, '-B', '-m', 'garns.library', str(path), *options],
                              cwd=HERE.parent, text=True, capture_output=True)

    def test_protected_access_tracks_selected_ancestry(self):
        base = ('module A[type T] {protected type P=Integer} '
                'specialize module A[Text] {protected type P=Text} ')
        for body, strict_exit in [
            ('module B[type U] inherits A[U] {public type X=P}', 0),
            ('module B[type U] inherits A[U] {public type X=A[U].P}', 3),
            ('alias Base=A module B[type U] inherits Base[U] {public type X=P}', 0),
            ('module Mid[type V] inherits A[V] {} '
             'module B[type U] inherits Mid[U] {public type X=P}', 3),
            ('module B[type U] inherits A[U] {public module Child[type V] {public type X=P}}', 0),
        ]:
            for order in [(), ('Text',), ('Integer', 'Text'), ('Text', 'Integer')]:
                with self.subTest(body=body, order=order):
                    source = base + body + ''.join(f' create B[{t}] as b{i}' for i, t in enumerate(order))
                    snapshot = native.parse_application_documents([('main.garns', source)])
                    strict = snapshot.check(require_complete=True)
                    ordinary = snapshot.check()
                    self.assertEqual(strict, snapshot.check(require_complete=True))
                    self.assertEqual(codes(strict), [])
                    self.assertEqual(strict['exit_code'], strict_exit)
                    self.assertEqual(ordinary['exit_code'], 0)
                    for report in (ordinary, strict):
                        targets = [d['resolved']['target']['name'] for d in report['declarations']
                                   if d['name'] == 'X' and d['applied']]
                        self.assertCountEqual(targets, order)

    def test_protected_access_stays_local_to_derived_scope(self):
        base = ('module A[type T] {protected type P=Integer} '
                'specialize module A[Text] {protected type P=Text} '
                'module B[type U] inherits A[U] {public type X=P} ')
        for receiver in ('A', 'B'):
            outside = f'alias External={receiver}[Text].P '
            create = 'create B[Text] as b '
            for tail in (outside + create, create + outside):
                report = check(base + tail)
                self.assertEqual(codes(report), ['E_VISIBILITY'])
                self.assertEqual(report['diagnostics'][0]['column'], (base + tail).index('.P') + 1)
                self.assertEqual([d['resolved']['target']['name'] for d in report['declarations']
                                  if d['name'] == 'X' and d['applied']], ['Text'])

    def test_unused_errors_and_origins(self):
        report = check('module Bad { public type Item=Missing public type Other=Absent }')
        self.assertFalse(report['passed'])
        self.assertFalse(report['complete'])
        self.assertEqual(report['exit_code'], 1)
        self.assertEqual([(d['code'], d['line'], d['column'], [n['column'] for n in d['related']])
                          for d in report['diagnostics']],
                         [('E_NAME', 1, 31, [1, 21]), ('E_NAME', 1, 57, [1, 46])])

    def test_cli_and_loaded_obligation(self):
        source = 'module Generic[module Dependency] {public type Item=Dependency.Future}'
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / 'source.garns'
            self.assertEqual(self.command(path).returncode, 2)
            path.write_text('import "absent.garns" as p')
            missing = self.command(path)
            self.assertEqual(missing.returncode, 2)
            self.assertIn('E_IMPORT_LOAD', missing.stderr)
            path.write_text(source)
            snapshot = native.load_library_documents([str(path)])
            for options, status in [((), 0), (('--require-complete',), 3)]:
                result = self.command(path, *options)
                self.assertEqual(result.returncode, status, result.stderr)
                report = json.loads(result.stdout)
                self.assertEqual(report, snapshot.check(bool(options)))
                self.assertTrue(report['passed'])
                self.assertFalse(report['complete'])
                self.assertEqual(report['coverage']['pending'], 1)
                obligation, = report['dependent_obligations']
                self.assertEqual(obligation['parameters'][0]['name'], 'Dependency')
                self.assertEqual(obligation['member'], 'Future')
                self.assertEqual(obligation['expression'], ['Dependency', '.', 'Future'])
                self.assertEqual([json.loads(d)['code'] for d in result.stderr.splitlines()],
                                 ['E_INCOMPLETE'] if status else [])
            path.write_text('module Bad { public type Item=Missing }')
            self.assertEqual(self.command(path).returncode, 1)
            self.assertEqual(snapshot.check(True)['exit_code'], 3)

    def test_imports_and_substitution(self):
        with tempfile.TemporaryDirectory() as folder:
            base = Path(folder) / 'base.garns'
            base.write_text('export module Base[type T] {public type Item=T}')
            path = base.with_name('main.garns')
            path.write_text('import "base.garns" as p select {Base} '
                            'module Child[type U] inherits Base[list[U]] {} '
                            'module Grand[type V] inherits Child[V] {} '
                            'create Grand[Text] as words create Grand[Integer] as numbers '
                            'alias A=words.Item alias B=numbers.Item')
            result = self.command(path, '--require-complete')
            self.assertEqual(result.returncode, 0, result.stderr)
            report = json.loads(result.stdout)
            self.assertEqual(report['files'], 2)
            for name, leaf in [('A', 'Text'), ('B', 'Integer')]:
                item = named(report, name)['resolved']['target']
                self.assertEqual(item['family']['name'], 'list')
                self.assertEqual(item['arguments'][0]['name'], leaf)
            base.write_text('module Base[type T] {public type Item=T}')
            self.assertEqual(self.command(path).returncode, 1)
        fixture = native.load_library_documents([str(HERE / 'frontend_fixtures' / f.name)
                                                 for f in (HERE / 'frontend_fixtures').glob('*.garns')])
        self.assertTrue(fixture.check()['complete'])

    def test_callers_and_identity(self):
        private = 'module Secret {private alias Hidden=1 public alias Via=Secret.Hidden} '
        outside = 'alias Direct=Secret.Hidden '
        for text in [private + outside, outside + private]:
            report = check(text)
            self.assertEqual(codes(report), ['E_VISIBILITY'])
            self.assertEqual(named(report, 'Via')['value'], 1)
        report = check('module M{} create M as a create M as b alias I=Integer alias J=I')
        self.assertTrue(report['complete'])
        self.assertNotEqual(named(report, 'a')['identity'], named(report, 'b')['identity'])
        self.assertEqual(named(report, 'I')['identity'], named(report, 'J')['identity'])

    def test_types_values_requirements_and_creation(self):
        for source, code in [
            ('module M {} module Bad { public type Item=M }', 'E_TYPE'),
            ('module A inherits B {} module B inherits A {}', 'E_INHERITANCE_CYCLE'),
            ('module A inherits Integer {}', 'E_BASE'),
            ('module A {public type X=Text} module B inherits A {public type X=Text}', 'E_OVERRIDE_REQUIRED'),
            ('module M[type T] {} alias A=M[1]', 'E_ARGUMENT_KIND'),
            ('module M[value N: Integer] requires evaluate(N>0) {} alias A=M[0]', 'E_TEMPLATE_REQUIREMENT'),
            ('concept C = evaluate(Missing)', 'E_NAME'),
            ('create Integer as bad', 'E_CREATE_DEFINITION'),
            ('module M[type T=1]{}', 'E_ARGUMENT_KIND'),
            ('module M[value T: Integer="a"]{}', 'E_CONSTANT_OPERAND_TYPE'),
            ('module M {public type X=Integer requires Missing}', 'E_NAME'),
            ('module M {public record R {id:Integer default Missing}}', 'E_NAME'),
            ('module M {public query Q() {select {Missing}}}', 'E_NAME'),
            ('module M[type T=Missing] {}', 'E_NAME'),
            ('module X[type T]{} specialize module X[Text]{} specialize module X[Text]{}',
             'E_DUPLICATE_SPECIALIZATION'),
            ('module M {record R {id:Integer} resource Rows of R {identity(bad) supplied}}', 'E_MEMBER'),
            ('renamer R {proposal "out"}', 'E_RENAMER_CONTEXT'),
        ]:
            with self.subTest(source=source):
                self.assertIn(code, codes(check(source)))
        report = check('concept Ok[value N:Integer]=evaluate(N>0) alias Yes=Ok[1] alias No=Ok[0] '
                       'alias Big=99999999999999999999999999999999')
        self.assertTrue(report['passed'], report['diagnostics'])
        self.assertIs(named(report, 'Yes')['value'], True)
        self.assertIs(named(report, 'No')['value'], False)
        self.assertEqual(named(report, 'Big')['value'], int('9' * 32))

    def test_protected_inheritance(self):
        for visibility, expected in [('private', ['E_VISIBILITY']), ('protected', [])]:
            report = check('module M {' + visibility + ' type T=Text} module D inherits M {public type X=T}')
            self.assertEqual(codes(report), expected)
        self.assertEqual(codes(check('module M {protected type T=Text} module D inherits M {} alias X=D.T')),
                         ['E_VISIBILITY'])

    def test_library_world_obligations(self):
        report = native.load_library_documents([str(HERE / 'analysis_fixtures/main.garns')]).check()
        self.assertEqual([(d['code'], d['line'], d['column'], sorted(n['line'] for n in d['related']))
                          for d in report['diagnostics']], [('E_WORLD_INCOMPLETE', 16, 11, [10, 14]),
                                                          ('E_WORLD_INCOMPLETE', 22, 11, [10, 20])])

    def test_packs(self):
        report = check((HERE.parent / 'native/resolver/tests/data/templates/peeling.garns').read_text())
        self.assertTrue(report['passed'], report['diagnostics'])
        for name in ['empty', 'many']:
            self.assertEqual(named(report, name)['target'], 'Integer')
        report = check(ZIP)
        self.assertEqual([(d['code'], d['column']) for d in report['diagnostics']],
                         [('E_PACK_LENGTH_MISMATCH', 134), ('E_PACK_INDEX', 202),
                          ('E_PACK_INDEX', 245), ('E_PACK_INDEX', 277), ('E_NAME', 511)])

    def test_capture_origins(self):
        for first in ['A', 'F']:
            with self.subTest(first=first):
                snapshot = native.parse_application_documents([
                    ('warm', 'import "source" as p alias Warm=p.Test.' + first),
                    ('source', FORWARD + ' export Test')])
                report = snapshot.check()
                error, = report['diagnostics']
                self.assertEqual((error['code'], error['file'], error['line'], error['column']),
                                 ('E_ARGUMENT_KIND', 'source', 1, 348))
                self.assertEqual([n['column'] for n in error['related']], [229, 330, 93, 1, 184, 219])
                self.assertEqual(len({named(report, name)['identity'] for name in 'ABEF'}), 1)
                self.assertNotEqual(named(report, 'A')['identity'], named(report, 'C')['identity'])

    def test_public_forwarding_report(self):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "main.garns"
            path.write_text(FORWARD)
            result = self.command(path)
            self.assertEqual(result.returncode, 1, result.stderr)
            error, = json.loads(result.stdout)["diagnostics"]
            self.assertEqual((error["code"], error["line"], error["column"]),
                             ("E_ARGUMENT_KIND", 1, 348))
            self.assertIn("M[]", error["message"])
            self.assertEqual([(n["declaration"], n["line"], n["column"]) for n in error["related"]],
                             [("Test", 1, 229), ("D", 1, 330), ("X", 1, 93), ("M", 1, 1),
                              ("Xs", 1, 184), ("forwarded argument", 1, 219)])

    def test_transitive_protected_access(self):
        chain = ('module A {protected type T=Text} module B inherits A {} '
                 'module C inherits B {public type X=T} ')
        self.assertTrue(check(chain, require_complete=True)['complete'])
        for source in ['alias Bad=C.T ' + chain, chain + 'alias Bad=C.T']:
            report = check(source)
            self.assertEqual(codes(report), ['E_VISIBILITY'])
            self.assertEqual(named(report, 'X')['category'], 'Type')

    def test_key_paths_and_types(self):
        for key, status in [('id', 0), ('n.x', 0), ('n', 1), ('o', 1), ('l', 1),
                            ('id.bad', 1), ('id,id', 1), ('n.missing', 1)]:
            with self.subTest(key=key):
                source = ('module M {record N {x:Text} record R {id:Integer n:N '
                          'o:Integer optional l:list[Integer]} source S of R {key(' + key + ')}}')
                report = check(source, require_complete=True)
                self.assertEqual(report['exit_code'], status)
                self.assertEqual(codes(report), ['E_COLLECTION_KEY'] * status)

    def test_pending_bases_and_concrete_nested_fields(self):
        report = check('module A[type T] {} module B[module D] inherits A[D.Bad] {}',
                       require_complete=True)
        self.assertEqual(report['exit_code'], 3)
        pending, = report['dependent_obligations']
        self.assertEqual(pending['parameters'][0]['name'], 'D')
        self.assertIn('Bad', pending['expression'])
        report = check('module M[module D] {public record R {id:D.Bad}} module X {} create M[X] as a')
        self.assertEqual(codes(report), ['E_MEMBER'])
        self.assertEqual(report['exit_code'], 1)
        self.assertEqual(codes(check('module A inherits Missing {}')), ['E_NAME'])
        self.assertEqual(check('module D[...Xs] {public alias F=Xs...[0]}',
                               require_complete=True)['exit_code'], 3)

    def test_body_requirements(self):
        self.assertEqual(codes(check('module M {require module Missing == Other}')), ['E_NAME'] * 2)
        prefix = 'module X {} create X as a create X as b '
        self.assertTrue(check(prefix + 'module M {require module a == a}')['complete'])
        self.assertEqual(codes(check(prefix + 'module M {require module a == b}')), ['E_INSTANCE_IDENTITY'])
        self.assertEqual(codes(check('module M {record R {id:Integer default "bad"}}')),
                         ['E_CONSTANT_OPERAND_TYPE'])

    def test_resolved_base_access(self):
        for base in ['A', 'Base']:
            chain = ('module A {protected type T=Text} alias Base=A '
                     'module B inherits ' + base + ' {public type X=T} ')
            self.assertTrue(check(chain, require_complete=True)['complete'])
            for source in ['alias Bad=B.T ' + chain, chain + 'alias Bad=B.T']:
                self.assertEqual(codes(check(source)), ['E_VISIBILITY'])

    def test_bound_owners(self):
        generic = 'module A[type T] {} module B[module D] inherits A[D.Bad] {} '
        equality = ('module X {} create X as a create X as b '
                    'module M[component A:X.Surface, component B:X.Surface] '
                    '{require module A == B} ')
        for source, code in [(generic + 'module X {} create B[X] as a', 'E_MEMBER'),
                             (equality + 'create M[a,b] as bad', 'E_INSTANCE_IDENTITY')]:
            with self.subTest(source=source):
                report = check(source, require_complete=True)
                self.assertEqual(report['exit_code'], 1)
                self.assertIn(code, codes(report))
        self.assertTrue(check(equality + 'create M[a,a] as good')['passed'])

    def test_generic_source_key(self):
        source = 'module M[type T] {record R {id:T} source S of R {key(id)}} '
        report = check(source, require_complete=True)
        self.assertEqual(report['exit_code'], 3)
        self.assertFalse(report['complete'])
        pending, = report['dependent_obligations']
        self.assertEqual(pending['role'], 'key')
        self.assertEqual(pending['parameters'][0]['name'], 'T')
        self.assertTrue(check(source + 'create M[Integer] as ok')['passed'])
        invalid = check(source + 'create M[list[Integer]] as bad')
        self.assertEqual(invalid['exit_code'], 1)
        self.assertIn('E_COLLECTION_KEY', codes(invalid))

    def test_specialized_base_visibility(self):
        for modifier in ['public', 'protected']:
            for reference in ['P', 'A[Text].P']:
                source = ('module A[type T] {} specialize module A[Text] {'
                          + modifier + ' type P=Text} module B inherits A[Text] {public type X='
                          + reference + '} ')
                with self.subTest(modifier=modifier, reference=reference):
                    report = check(source, require_complete=True)
                    self.assertEqual(report['exit_code'], 0, report['diagnostics'])
                    for outside in ['alias Other=A[Text].P ', 'alias Other=B.P ']:
                        for program in [source + outside, outside + source]:
                            self.assertEqual(codes(check(program)),
                                             ['E_VISIBILITY'] if modifier == 'protected' else [])

    def test_shared_bases_and_adoption(self):
        for clause in ['shared inherit Missing', 'public shared inherit Missing as a']:
            report = check('module M {' + clause + '}', require_complete=True)
            self.assertEqual(codes(report), ['E_NAME'])
            self.assertEqual(report['exit_code'], 1)
        self.assertEqual(codes(check('module X {} module M {shared inherit X}')), ['E_SHARED_INSTANCE'])
        self.assertTrue(check('module X {} create X as x module M {shared inherit x}')['complete'])
        source = ('module X {} create X as x module M[component C:X.Surface] '
                  '{shared inherit C} create M[x] as m')
        result = check(source)
        self.assertTrue(result['passed'], result['diagnostics'])
        self.assertEqual(len(result['dependent_obligations']), 1)
        report = check('module M {adopt Missing using Other {}}', require_complete=True)
        self.assertEqual(codes(report), ['E_NATIVE_REPORT_UNSUPPORTED'])
        self.assertFalse(report['complete'])
        self.assertEqual(report['exit_code'], 1)

    def test_depth_and_reuse(self):
        report = check(DEPTH, max_depth=5)
        self.assertEqual([(e['code'], e['column']) for e in report['diagnostics']],
                         [('E_ALIAS_LIMIT', 132), ('E_ALIAS_LIMIT', 152)])
        self.assertEqual(named(report, 'Good')['target'], 'Integer')


# Positions are fixed by the synthetic sources for reviews.tsv rows 884–887.
FORWARD = 'module M[...Xs] {} module N[type T = Integer] {} alias ReturnFamily[type T] = M module Take[module X] {} module Default[module X = M] { public alias Result = Take[X] } module Forward[...Xs] { public alias Result = Take[Xs...] } module Test { public alias A = Take[M]; public alias B = Take[M[]]; public alias C = Take[N]; public alias D = Forward[M].Result; public alias E = Default[].Result; public alias F = Take[ReturnFamily[Text]] }'
ZIP = 'module Tuple[...Xs] {} module Pair[type A, type B] {} module Outer[...Ks] { public module Inner[...Vs] { public alias Result = Tuple[Pair[Ks, Vs]...] } } module Index[...Xs] { public alias Far = Xs...[4294967296]; public alias Negative = Xs...[-1]; public alias Empty = Xs...[0] } module Test { public alias mismatch = Outer[Text].Inner[Integer, Boolean].Result; public alias far = Index[Text].Far; public alias negative = Index[Text].Negative; public alias empty = Index[].Empty; public alias missing = Tuple[Missing]; public alias closed_list = [1] }'
DEPTH = 'module Test { public alias A = B; public alias B = C; public alias C = D; public alias D = E; public alias E = F; public alias F = G; public alias G = Integer; public alias Good = Integer }'
