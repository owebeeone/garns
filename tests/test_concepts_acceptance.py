"""All-family concepts breadth through both supported representation routes."""
from pathlib import Path
import unittest
from unittest.mock import patch

from garns.parser import make_parser, parse_text, tree_document
from garns.frontend.resolver import Resolver
from garns.frontend.module_collector import collect_modules
from garns.frontend.module_creation import create_components
from garns.frontend.instantiation_context import Severity
from garns.frontend import template_core
from garns.values import BooleanValue, ListValue, ValueKind


FAMILIES = ('module', 'world', 'build', 'deployment', 'type', 'intent', 'record',
            'trait', 'value', 'recipe read', 'recipe mutate', 'profile', 'alias', 'concept')
MODULAR = {'module', 'world', 'build', 'deployment'}


class ConceptsAcceptanceTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.parser = make_parser()

    def routes(self, source, succeeds=True):
        path = Path('concepts-acceptance.garns').resolve()
        docs = {path: tree_document(parse_text(source, self.parser), source, str(path))}
        resolver = Resolver(docs)
        report = resolver.run()
        collection = collect_modules(docs)
        context = create_components(collection)
        errors = [d for d in (*collection.diagnostics, *context.diagnostics) if d.severity is Severity.ERROR]
        self.assertEqual(not report['diagnostics'], succeeds, ('promoted', source, report['diagnostics'], 'candidate errors', errors))
        self.assertEqual(not errors, succeeds, ('candidate', source, errors))
        if not succeeds:
            self.assertTrue(all('UNSUPPORTED' not in d['code'] and d['code'] != 'E_INTERNAL'
                                for d in report['diagnostics']), report['diagnostics'])
            self.assertTrue(all(d['line'] > 0 and d['column'] > 0 for d in report['diagnostics']))
            self.assertTrue(all('unsupported' not in d.message.lower() and 'unimplemented' not in d.message.lower()
                                for d in errors), errors)
        return resolver, context

    def tail(self, kind, selected=False):
        typed = 'Integer' if selected else 'T'
        if kind in MODULAR:
            return '{public type Marker=' + typed + '}'
        if kind in {'record', 'trait'}:
            return '{item:' + typed + '}'
        if kind == 'intent':
            return ':' + typed
        if kind in {'profile', 'recipe read', 'recipe mutate'}:
            return '{}'
        if kind == 'concept':
            return '= evaluate(true);'
        return '=' + typed + ';'

    def family_source(self, kind, actual='Integer,1', primary_guard='', specials=''):
        definitions = (f'{kind} F<type T,value N:Integer> {primary_guard} {self.tail(kind)} ' + specials)
        if kind in MODULAR:
            return definitions + f'export create F::<{actual}> as selected'
        return 'module M {public ' + definitions + f'public alias Chosen=F::<{actual}>;}} export create M as selected'

    def test_every_kind_true_false_local_and_pending_to_bound(self):
        for kind in FAMILIES:
            for actual, succeeds in [('Integer,1', True), ('Integer,0', False)]:
                with self.subTest(kind=kind, actual=actual):
                    self.routes(self.family_source(kind, actual, 'requires evaluate(N > 0)'), succeeds)
            # An uninstantiated generic condition must stay pending.
            source = self.family_source(kind, primary_guard='requires evaluate(N > 0)')
            source = (f'{kind} F<type T,value N:Integer> requires evaluate(N > 0) {self.tail(kind)}'
                      if kind in MODULAR else f'module M {{public {kind} F<type T,value N:Integer> requires evaluate(N > 0) {self.tail(kind)}}}')
            with self.subTest(kind=kind, form='generic-only'):
                self.routes(source)

    def test_every_kind_guarded_primary_full_partial_shared_owners(self):
        for kind in FAMILIES:
            specials = (f'specialize {kind} F::<Text,1> requires evaluate(true) {self.tail(kind, True)} '
                        f'specialize<type U,value K:Integer> {kind} F::<list::<U>,K> '
                        f'requires evaluate(K > 0) {self.tail(kind, True)} ')
            for actual, marker in [('Integer,1', kind + ' F'), ('Text,1', 'specialize '),
                                   ('list::<Integer>,1', 'specialize<')]:
                with self.subTest(kind=kind, actual=actual):
                    source = self.family_source(kind, actual, 'requires evaluate(N > 0)', specials)
                    with patch.object(template_core, 'bind_formals', wraps=template_core.bind_formals) as bind, \
                         patch.object(template_core, 'match_pattern', wraps=template_core.match_pattern) as match, \
                         patch.object(template_core, 'most_specific', wraps=template_core.most_specific) as order:
                        resolver, context = self.routes(source)
                    self.assertGreaterEqual(bind.call_count, 2)
                    self.assertGreaterEqual(match.call_count, 2)
                    self.assertGreaterEqual(order.call_count, 2)
                    symbols = {s.uid: s for s in resolver.symbols}
                    selected = [symbols[t['selected']] for t in resolver.selection_trace if symbols[t['family']].name == 'F']
                    self.assertTrue(selected)
                    self.assertTrue(all(s.node['span']['start'] == source.index(marker) for s in selected))

    def test_every_kind_family_role_and_primary_only_restriction(self):
        for kind in FAMILIES:
            full = f'specialize {kind} F::<Text,0> {self.tail(kind, True)} '
            with self.subTest(kind=kind, scenario='primary-local-does-not-restrict-full'):
                self.routes(self.family_source(kind, 'Text,0', 'requires all evaluate(N >= 0) requires evaluate(N > 0)', full))
            with self.subTest(kind=kind, scenario='family-rejects-full'):
                self.routes(self.family_source(kind, 'Text,0', 'requires all evaluate(N > 0)', full), False)
            forbidden = f'specialize {kind} F::<Text,1> requires all evaluate(true) {self.tail(kind, True)} '
            with self.subTest(kind=kind, scenario='family-on-specialization'):
                self.routes(self.family_source(kind, 'Text,1', '', forbidden), False)

    def test_every_kind_different_same_pattern_guards_and_order_invariance(self):
        for kind in FAMILIES:
            positive = (f'specialize<type U,value K:Integer> {kind} F::<U,K> '
                        f'requires evaluate(K > 0) {self.tail(kind, True)} ')
            negative = (f'specialize<type V,value L:Integer> {kind} F::<V,L> '
                        f'requires evaluate(L < 0) {self.tail(kind, True)} ')
            for specials in [positive + negative, negative + positive]:
                for actual, marker in [('Integer,1', 'K > 0'), ('Integer,-1', 'L < 0'), ('Integer,0', None)]:
                    with self.subTest(kind=kind, actual=actual, reverse=specials.startswith(negative)):
                        source = self.family_source(kind, actual, '', specials)
                        resolver, context = self.routes(source)
                        symbols = {s.uid: s for s in resolver.symbols}
                        chosen = [symbols[t['selected']] for t in resolver.selection_trace if symbols[t['family']].name == 'F']
                        expected = source.rfind('specialize<', 0, source.index(marker)) if marker else source.index(kind + ' F')
                        self.assertTrue(chosen)
                        self.assertTrue(all(s.node['span']['start'] == expected for s in chosen))

    def test_filtering_precedes_pattern_specificity_in_both_directions(self):
        for full_flag, partial_flag, marker in [('false', 'true', 'specialize<'),
                                               ('true', 'false', 'specialize module')]:
            source = ('module F<type T> {} '
                      'specialize<type U> module F::<list::<U>> requires evaluate(' + partial_flag + ') {} '
                      'specialize module F::<list::<Text>> requires evaluate(' + full_flag + ') {} '
                      'export create F::<list::<Text>> as selected')
            with self.subTest(full=full_flag, partial=partial_flag):
                resolver, context = self.routes(source)
                symbols = {s.uid: s for s in resolver.symbols}
                self.assertTrue(all(symbols[t['selected']].node['span']['start'] == source.index(marker)
                                    for t in resolver.selection_trace if symbols[t['family']].name == 'F'))
                selected = next(item for item in context.objects if item.name == 'selected')
                self.assertEqual(selected.component.definition.selected_body.syntax['span']['start'], source.index(marker))

    def test_named_concept_defaults_and_captured_forwarding_in_both_routes(self):
        source = ('concept Positive<value N:Integer = 1> = evaluate(N > 0) '
                  'module Outer<value N:Integer> {public concept Captured<value Extra:Integer = 0> '
                  '= evaluate(Positive::<N + Extra>) public module Inner<value Extra:Integer = 0> '
                  'requires evaluate(Captured::<Extra>) {} create Inner as inner} '
                  'export create Outer::<2> as selected')
        self.routes(source)
        self.routes(source.replace('Outer::<2>', 'Outer::<-1>'), False)

    def test_direct_named_and_alias_concept_results_match(self):
        prefix = ('module Yes {public type Key=Integer} module No {} '
                  'concept HasKey<module M> = supports(M.Key) '
                  'alias HasKeyAlias<module M> = HasKey::<M>; ')
        for condition in ['supports(M.Key)', 'evaluate(HasKey::<M>)', 'evaluate(HasKeyAlias::<M>)']:
            for provider, succeeds in [('Yes', True), ('No', False)]:
                with self.subTest(condition=condition, provider=provider):
                    self.routes(prefix + 'module Consumer<module M> requires ' + condition +
                                ' {} export create Consumer::<' + provider + '> as selected', succeeds)

    def test_boolean_default_forwarding_and_typed_empty_lists_in_both_routes(self):
        for actual in ['true', 'false']:
            resolver, context = self.routes('module Sink<value B:Boolean,value Items:list::<Boolean> = []> {} '
                'module Outer<value B:Boolean = true> {create Sink::<B,[]> as inner} export create Outer::<' + actual + '> as selected')
            sink = next(component for component in resolver.components.values() if component.symbol.name == 'Sink' and
                        any(isinstance(ref.symbol.constant, BooleanValue) for ref in component.env.values()))
            constants = [ref.symbol.constant for ref in sink.env.values()]
            self.assertIn(BooleanValue(actual == 'true'), constants)
            self.assertIn(ListValue(ValueKind.BOOLEAN, ()), constants)
            inner = next(item for item in context.objects if item.name == 'inner')
            values = [bound.argument.value for bound in inner.component.definition.environment.bindings.values()]
            self.assertIn(BooleanValue(actual == 'true'), values)
            self.assertIn(ListValue(ValueKind.BOOLEAN, ()), values)
        self.routes('module Sink<value B:Boolean = false,value Items:list::<Boolean> = []> {} export create Sink as selected')
        self.routes('module Sink<value Items:list::<Boolean>> {} export create Sink::<[true,false]> as selected')
        self.routes('module Sink<value Items:list::<Boolean>> {} export create Sink::<[true,1]> as selected', False)


if __name__ == '__main__':
    unittest.main()
