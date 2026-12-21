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

    def test_type_parameters_cannot_supply_boolean_values(self):
        for tag, argument, valid in [('type', 'Boolean', False), ('value', 'true', True)]:
            for use in ('', f' export create M[{argument}] as ok'):
                source = f'module M[{tag} T:Boolean] {{predicate P()=T}}' + use
                with self.subTest(source=source):
                    result = documents(source).check(True)
                    self.assertEqual([d['code'] for d in result['diagnostics']],
                                     [] if valid else ['E_TYPE'])

    def test_value_formals_have_value_types_and_cannot_be_types(self):
        for body in ('type R=Text requires N', 'predicate P(x:N)=true'):
            result = documents('module M[value N:Integer] {' + body + '}').check()
            self.assertEqual([d['code'] for d in result['diagnostics']], ['E_TYPE'])

    def test_scheduled_requirements_must_be_boolean(self):
        for expr in ('true', 'false', 'Text', 'Boolean'):
            source = 'world App {intent L:Text requires ' + expr + '}' + ROOT
            doc = documents(source)
            for result in (doc.check(True), doc.analyze('main')):
                self.assertEqual([(d['code'], d['column']) for d in result['diagnostics']],
                                 [] if expr in ('true', 'false') else [('E_TYPE', 35)])

    def test_applied_validators_recheck_parameter_and_field_types(self):
        for header in ('intent R[type T]:T', 'type R[type T]=T'):
            for template, separator, ty in [('predicate P(%s)=true', ',', 'R[%s]'),
                                            ('record S {%s}', ';', 'R[%s]'),
                                            ('record S {%s}', ';', 'list[R[%s]]')]:
                for inputs in (['Text'], ['Integer'], ['Text', 'Integer'], ['Integer', 'Text']):
                    members = separator.join(f'{name}:{ty % t}' for name, t in zip('xy', inputs))
                    source = f'module M {{{header} requires $=="abc" {template % members}}}'
                    with self.subTest(source=source):
                        doc = documents(source)
                        for strict in (False, True):
                            result = doc.check(strict)
                            invalid = 'Integer' in inputs
                            self.assertEqual(result['exit_code'], 1 if invalid else 3 if strict else 0)
                            self.assertEqual([(d['code'], d['column']) for d in result['diagnostics']],
                                             [('E_TYPE', source.index('$')+1)] if invalid else [])
                            self.assertEqual(len(result['dependent_obligations']), 1)
                            self.assertEqual([a['selected']['name'] for a in result['template_applications']],
                                             ['R'] * len(inputs))

    def test_grouping_preserves_the_formal_value_type(self):
        for expr in ('N', '(N)', '((N))'):
            for kind in ('Boolean', 'Integer'):
                source = f'module M[value N:{kind}] {{type R=Text requires {expr}}}'
                with self.subTest(source=source):
                    report = documents(source).check(True)
                    self.assertEqual([d['code'] for d in report['diagnostics']],
                                     [] if kind == 'Boolean' else ['E_TYPE'])

    def test_intermediate_owner_can_apply_a_validator(self):
        for arg in ('Integer', 'Text'):
            source = ('module M {intent R[type T]:T requires $=="abc" '
                      'intent Q[type U]:R[U] predicate P(x:Q[' + arg + '])=true}')
            doc = documents(source)
            for strict in (False, True):
                result = doc.check(strict)
                self.assertEqual(result['exit_code'], 1 if arg == 'Integer' else 3 if strict else 0)
                self.assertEqual([(d['code'], d['column']) for d in result['diagnostics']],
                                 [('E_TYPE', 39)] if arg == 'Integer' else [])

    def test_declared_carriers_keep_their_applied_arguments(self):
        prefix = 'module M {type A=list[Text] type B=list[Integer] type C=B predicate P(x:A)=true '
        for use in ('predicate Q(x:%s)=P(x)', 'intent L:%s requires P($)'):
            for carrier in ('A', 'B', 'C', 'list[Text]', 'list[Integer]'):
                source = prefix + use % carrier + '}'
                with self.subTest(source=source):
                    report = documents(source).check(True)
                    self.assertEqual([d['code'] for d in report['diagnostics']],
                                     [] if carrier in ('A', 'list[Text]') else ['E_ARGUMENT_KIND'])

    def test_concrete_record_members_recheck_validators(self):
        prefix = 'module M {intent R[type T]:T requires $=="abc" record Q[type U] {v:R[U]} '
        for use in ('predicate P(x:Q[%s])=true', 'record S {x:Q[%s]}', 'record S {x:list[Q[%s]]}'):
            for arg in ('Text', 'Integer'):
                source = prefix + use % arg + '}'
                with self.subTest(source=source):
                    doc = documents(source)
                    for strict in (False, True):
                        result = doc.check(strict)
                        invalid = arg == 'Integer'
                        self.assertEqual(result['exit_code'], 1 if invalid else 3 if strict else 0)
                        self.assertEqual([(d['code'], d['column']) for d in result['diagnostics']],
                                         [('E_TYPE', 39)] if invalid else [])
                        self.assertEqual([a['selected']['name'] for a in result['template_applications']],
                                         ['Q', 'R'])
        special = prefix + 'specialize record Q[Integer] {v:Text} predicate P(x:Q[Integer])=true}'
        self.assertTrue(documents(special).check()['passed'])
        recursive = 'module M {record Q[type T]{next:Q[T]} record S {x:Q[Integer]}}'
        self.assertTrue(documents(recursive).check()['passed'])
