"""Runtime predicate checking also covers unused declarations in library mode."""
import unittest

from garns import parse_document
from garns._snapshot import snapshots
from garns.resolved_graph import from_graph_json, resolve_application_sources


def documents(source):
    return snapshots({'main': parse_document(source, 'main')})


ROOT = ' create App as app build mainBuild {world app}'
PREDICATE = 'predicate IsLong(text:Text)=text=="xyz" '


class LibraryPredicates(unittest.TestCase):
    def test_checked_named_and_positional_calls(self):
        for clause in ('intent Label:Text requires IsLong($)',
                       'type Label=Text requires IsLong(text=$)',
                       'intent Label:Text requires IsLong($) and length($)>0'):
            with self.subTest(clause=clause):
                source = 'world App {' + PREDICATE + clause + '}' + ROOT
                doc = documents(source)
                for report in (doc.check(True), doc.analyze('main'), doc.check()):
                    self.assertEqual(report['diagnostics'], [])
                    self.assertTrue(report['complete'])
                graph = resolve_application_sources({'main': source}, 'main')
                self.assertEqual(from_graph_json(graph.to_json()).state, graph.state)

    def test_unused_definition_errors_are_checked_at_the_source(self):
        for body, token, code in [
                ('intent Label:Text requires 3', '3', 'E_TYPE'),
                ('predicate P(x:Text)=x', 'x', 'E_TYPE'),
                ('predicate P(x:Missing)=true', 'Missing', 'E_NAME'),
                ('predicate P(x:Text)=absentName', 'absentName', 'E_NAME'),
                ('predicate P(x:Text)=x=="bad\tvalue"', '"bad', 'E_CONSTANT_INVALID_VALUE'),
                ('predicate P(x:Integer)=x=="abc"', 'x==', 'E_TYPE'),
                (PREDICATE + 'intent Label:Integer requires IsLong($)', '$', 'E_ARGUMENT_KIND'),
                (PREDICATE + 'intent Label:Text requires IsLong(y=$)', 'y=', 'E_NAME'),
                (PREDICATE + 'intent Label:Text requires IsLong()', 'IsLong()', 'E_ARGUMENT_KIND')]:
            with self.subTest(body=body):
                source = 'module Unused {' + body + '} world App {}' + ROOT
                doc = documents(source)
                self.assertTrue(doc.analyze('main')['passed'])
                result = doc.check()
                self.assertEqual(result['exit_code'], 1)
                self.assertEqual([(d['code'], d['line'], d['column']) for d in result['diagnostics']],
                                 [(code, 1, source.rindex(token) + 1)])

    def test_dependent_comparisons_are_rechecked_in_each_binding(self):
        definition = 'module M[type T] {predicate P(x:T)=x=="abc" intent S:T requires P($)}'
        doc = documents(definition)
        self.assertEqual(doc.check()['exit_code'], 0)
        strict = doc.check(True)
        self.assertEqual(strict['exit_code'], 3)
        self.assertEqual([d['role'] for d in strict['dependent_obligations']], ['predicate'] * 2)
        good = ' export create M[Text] as good'
        bad = ' export create M[Integer] as bad'
        self.assertTrue(documents(definition + good).check()['passed'])
        for suffix in (good + bad, bad + good):
            result = documents(definition + suffix).check()
            self.assertEqual([d['code'] for d in result['diagnostics']], ['E_TYPE'])
        for expr, code in [('x==missing', 'E_NAME'), ('x and 3', 'E_TYPE'), ('x+1', 'E_TYPE')]:
            source = definition.replace('x=="abc"', expr)
            self.assertEqual([d['code'] for d in documents(source).check()['diagnostics']], [code])

    def test_only_used_generic_inputs_require_a_binding(self):
        definition = 'module M[type T] {predicate P(x:T)=true}'
        self.assertTrue(documents(definition).check(True)['complete'])
        call = definition[:-1] + ' predicate Q()=P(3)}'
        self.assertEqual(documents(call).check(True)['exit_code'], 3)
        self.assertTrue(documents(call + ' export create M[Integer] as ok').check()['passed'])
        report = documents(call + ' export create M[Text] as bad').check()
        self.assertEqual([d['code'] for d in report['diagnostics']], ['E_ARGUMENT_KIND'])

    def test_matching_checks_arguments_of_the_same_family(self):
        template = 'module M {predicate P(x:list[Text])=true intent L:list[%s] requires P($)}'
        self.assertTrue(documents(template % 'Text').check()['passed'])
        bad = documents(template % 'Integer').check()
        self.assertEqual([d['code'] for d in bad['diagnostics']], ['E_ARGUMENT_KIND'])
