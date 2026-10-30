"""Bracket syntax is neutral until the receiver has a resolved category."""
from pathlib import Path
import unittest

from garns import parse_document, ValidationError
from garns.cst import children, reference_spine
from garns.frontend.resolver import Resolver


class SquareBracketTests(unittest.TestCase):
    def document(self, source, engine):
        return parse_document(source, 'brackets.garns', engine=engine)

    def diagnostics(self, expression, engine):
        source = ('module M {public predicate p(xs:list[Integer]) = ' + expression +
                  '} export create M as x')
        path = Path('brackets.garns').resolve()
        return Resolver({path: self.document(source, engine)}).run()['diagnostics']

    def test_comparison_actuals_do_not_need_angle_parentheses(self):
        source = 'module F[value B:Boolean] {} export create F[3 > 2 and 1 < 4] as x'
        documents = [self.document(source, engine) for engine in ('python', 'native')]
        self.assertEqual(documents[0], documents[1])
        for document in documents:
            path = Path('brackets.garns').resolve()
            self.assertEqual(Resolver({path: document}).run()['diagnostics'], [])

    def test_runtime_indexing_and_template_application(self):
        for engine in ('python', 'native'):
            for expression in ('xs[0] > 0', '[1,2][0] > 0', 'supports(xs[0]+1)',
                               'supports(xs[1/0])'):
                with self.subTest(engine=engine, expression=expression):
                    self.assertEqual(self.diagnostics(expression, engine), [])
            for expression, code in (('xs["bad"] > 0', 'E_INDEX_TYPE'),
                                     ('xs[0,1] > 0', 'E_ARITY')):
                with self.subTest(engine=engine, expression=expression):
                    self.assertIn(code, [item['code'] for item in self.diagnostics(expression, engine)])

    def test_optional_unions_and_both_optional_spellings(self):
        source = ('module M {public type U=optional[Text] | optional[Integer] '
                  'public record R {a:U b:optional Text c:optional[Text | Integer]}} '
                  'export create M as x')
        documents = [self.document(source, engine) for engine in ('python', 'native')]
        self.assertEqual(documents[0], documents[1])
        path = Path('brackets.garns').resolve()
        self.assertEqual(Resolver({path:documents[0]}).run()['diagnostics'], [])

    def test_local_value_shadowing_selects_indexing(self):
        source = ('module F[type T] {} module M {public predicate p(F:list[Integer]) = F[0]>0}'
                  ' export create M as x')
        for engine in ('python', 'native'):
            path = Path('brackets.garns').resolve()
            self.assertEqual(Resolver({path:self.document(source, engine)}).run()['diagnostics'], [])

    def test_identity_shadowing_and_builtin_identity_application(self):
        sources = [
            'module M {public predicate p(identity:list[Integer]) = identity[0]>0} export create M as x',
            'module M {public predicate p(identity:list[Integer]) = supports(identity[0]+1)} export create M as x',
            ('module M {public record Row {id:Text} public resource Rows of Row {identity(id) supplied}'
             ' public record Link {target:identity[Rows]}} export create M as x'),
            ('module Data {public record S {id:Text} public resource R of S {identity(id) supplied}} '
             'create Data as identity module Uses {public type Ref=identity[identity.R]}'),
        ]
        for engine in ('python', 'native'):
            for source in sources:
                with self.subTest(engine=engine, source=source):
                    path = Path('brackets.garns').resolve()
                    self.assertEqual(Resolver({path:self.document(source, engine)}).run()['diagnostics'], [])

    def test_catalogue_keys_survive_single_and_chained_aliases(self):
        prefix = ('module A {public record S {id:Text} public resource R of S {'
                  'identity(id) supplied catalogue by_id {domain(id); value row; '
                  'membership all; cardinality partial_function}} '
                  'public alias C=R.by_id; public alias D=C; ')
        for engine in ('python', 'native'):
            for receiver in ('R.by_id', 'C', 'D'):
                source = prefix+'public predicate P()='+receiver+'["x"].id == "x"} export create A as a'
                with self.subTest(engine=engine, receiver=receiver):
                    path = Path('brackets.garns').resolve()
                    self.assertEqual(Resolver({path:self.document(source, engine)}).run()['diagnostics'], [])

    def test_syntax_node_does_not_claim_application_or_index(self):
        source = 'module M {predicate p() = F[T](x)}'
        document = self.document(source, 'python')
        pending = [document['root']]
        while pending:
            node = pending.pop()
            if node['node'] == 'path' and node['span']['start'] == source.index('F[T]'):
                spine = reference_spine(node)
                self.assertEqual([step.kind for step in spine.steps], ['bracket', 'call'])
                break
            pending.extend(children(node))
        else:
            self.fail('missing bracketed reference')

    def test_superseded_marker_and_formals_are_rejected(self):
        for engine in ('python', 'native'):
            for source in ('module F<type T> {}', 'create F::<Integer> as x'):
                with self.subTest(engine=engine, source=source), self.assertRaises(ValidationError):
                    self.document(source, engine)


if __name__ == '__main__':
    unittest.main()
