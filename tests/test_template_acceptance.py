"""Final family/entry-point and resolved-visitor acceptance contracts."""
from pathlib import Path
import re
import unittest
from unittest.mock import patch

import test_constant_arguments as fixtures
from garns.frontend import template_core
from garns.frontend.creation_arguments import TypeValue
from garns.frontend.resolver import Resolver
from garns.frontend.model import Symbol
from garns.frontend.analysis import analyze_resolved
from garns.frontend.module_collector import collect_modules
from garns.frontend.module_creation import create_components
from garns.frontend.instantiation_context import Severity
from garns.parser import parse_text, tree_document
from garns.resolved_graph import from_documents, ExpressionVisitor, NameExpression
from garns.values import IntegerValue, StringValue, ListValue, ValueKind


FAMILIES = ('module', 'world', 'build', 'deployment', 'type', 'intent',
            'record', 'trait', 'value', 'recipe read', 'recipe mutate', 'profile', 'alias')


class TemplateAcceptanceTests(unittest.TestCase):
    setUpClass = classmethod(fixtures.ConstantArgumentTests.setUpClass.__func__)
    routes = fixtures.ConstantArgumentTests.routes

    def family_source(self, kind, actual):
        modular = kind in {'module', 'world', 'build', 'deployment'}
        if modular:
            primary, selected = '{public type Marker=T}', '{public type Marker=Integer}'
        elif kind in {'record', 'trait'}:
            primary, selected = '{item:T}', '{item:Integer}'
        elif kind == 'intent':
            primary, selected = ':T', ':Integer'
        elif kind in {'profile', 'recipe read', 'recipe mutate'}:
            primary = selected = '{}'
        else:
            primary, selected = '=T;', '=Integer;'
        definitions = (f'{kind} F<type T> {primary} '
                       f'specialize {kind} F<Text> {selected} '
                       f'specialize<type T> {kind} F<list<T>> {selected} ')
        if modular:
            return definitions+f'export create F<{actual}> as selected'
        return ('module M {public '+definitions+
                f'public alias Chosen=F<{actual}>;}} export create M as selected')

    def test_every_family_selects_primary_full_and_partial_through_shared_owners(self):
        for kind in FAMILIES:
            for actual, selection in (('Integer', 'primary'), ('Text', 'full'),
                                      ('list<Integer>', 'partial')):
                source = self.family_source(kind, actual)
                with self.subTest(kind=kind, selection=selection):
                    with patch.object(template_core, 'bind_formals', wraps=template_core.bind_formals) as bind, \
                         patch.object(template_core, 'match_pattern', wraps=template_core.match_pattern) as match, \
                         patch.object(template_core, 'most_specific', wraps=template_core.most_specific) as order:
                        resolver, context = self.routes(source)
                    self.assertGreaterEqual(bind.call_count, 2)
                    self.assertGreaterEqual(match.call_count, 2)
                    self.assertGreaterEqual(order.call_count, 2)
                    offsets = {'primary': source.index(kind+' F'),
                               'full': source.index('specialize '),
                               'partial': source.index('specialize<')}
                    symbols = {symbol.uid: symbol for symbol in resolver.symbols}
                    selected = [symbols[t['selected']] for t in resolver.selection_trace
                                if symbols[t['family']].name == 'F']
                    self.assertTrue(selected)
                    self.assertTrue(all(s.node['span']['start'] == offsets[selection] for s in selected))
                    if kind in {'module', 'world', 'build', 'deployment'}:
                        chosen = next(item for item in context.objects if item.name == 'selected')
                        target = chosen.component.definition
                    else:
                        chosen = next(item for item in context.objects if item.name == 'Chosen')
                        target = context.resolved_aliases[chosen.identity].value
                    if isinstance(target, TypeValue):
                        self.assertEqual(target.constructor, 'Integer')
                    else:
                        self.assertEqual(target.selected_body.syntax['span']['start'], offsets[selection])

    def test_grammar_template_inventory_matches_acceptance_matrix(self):
        grammar = (Path(__file__).parents[1]/'garns/grammar.lark').read_text(encoding='utf-8')
        productions = re.findall(r'^([a-z]\w*):([^\n]*(?:\n[ \t]+\|[^\n]*)*)', grammar, re.M)
        admitted = {name for name, body in productions if re.search(r'\btemplate_parameters\b', body)}
        admitted -= {'specialization_decl', 'template_parameter'}
        names = {'type': 'alias_decl', 'alias': 'name_alias_decl',
                 'recipe read': 'recipe_decl', 'recipe mutate': 'recipe_decl'}
        self.assertEqual(admitted, {names.get(kind, kind+'_decl') for kind in FAMILIES} | {'concept_decl'})

    def test_exact_value_specializations_use_evaluated_identity_and_formal_context(self):
        cases = (
            ('value V:Text', '"\\u00e9"', '"e"+"\\u0301"', True, ''),
            ('value V:list<Integer>', '[1,2]', '[1,1+1]', True, ''),
            ('value V:list<Integer>', '[1,2]', '[2,1]', False, ''),
            ('value V:list<Integer>', '[]', '[]', True, ''),
            ('type T,value V:list<T>', 'U,[]', 'Integer,[]', True, '<type U>'),
            ('type T,value V:list<T>', 'U,[]', 'Text,[]', True, '<type U>'),
            ('type T,value V:list<T>', 'U,[]', 'Integer,[1]', False, '<type U>'),
        )
        for formals, pattern, actual, specializes, free in cases:
            source = (f'module F<{formals}> {{public type Marker=Text}} '
                      f'specialize{free} module F<{pattern}> {{public type Marker=Integer}} '
                      f'export create F<{actual}> as selected')
            with self.subTest(pattern=pattern, actual=actual):
                resolver, context = self.routes(source)
                expected = source.index('specialize') if specializes else 0
                symbols = {symbol.uid: symbol for symbol in resolver.symbols}
                self.assertTrue(all(symbols[t['selected']].node['span']['start'] == expected
                                    for t in resolver.selection_trace))
                chosen = next(item for item in context.objects if item.name == 'selected')
                self.assertEqual(chosen.component.definition.selected_body.syntax['span']['start'], expected)

    def test_contextual_empty_patterns_order_full_before_partial_in_both_routes(self):
        for concrete in ('Integer', 'Text'):
            for typed, literal in (('list<T>', '[]'), ('list<T>', '([])'),
                                   ('list<list<T>>', '[[],[]]'), ('list<list<T>>', '([([]),([])])')):
                primary = f'module Types {{public intent Limit:Integer requires $>=0}} module F<type T,value V:{typed}> {{}} '
                partial = f'specialize<type U> module F<U,{literal}> {{}} '
                full = f'specialize module F<{concrete},{literal}> {{}} '
                for declarations in (partial+full, full+partial):
                    source = primary+declarations+f'export create F<{concrete},{literal}> as selected'
                    with self.subTest(concrete=concrete, literal=literal, declarations=declarations):
                        resolver, context = self.routes(source)
                        expected = source.index('specialize module')
                        symbols = {symbol.uid: symbol for symbol in resolver.symbols}
                        self.assertTrue(resolver.selection_trace)
                        self.assertTrue(all(symbols[t['selected']].node['span']['start'] == expected
                                            for t in resolver.selection_trace))
                        selected = next(item for item in context.objects if item.name == 'selected')
                        self.assertEqual(selected.component.definition.selected_body.syntax['span']['start'], expected)

    def test_literal_lists_do_not_erase_nominal_element_types(self):
        source = ('module Types {public intent Limit:Integer requires $>=0} '
                  'module F<type T,value V:list<T>> {} '
                  'specialize<type U> module F<U,[]> {} '
                  'export create F<Types.Limit,[]> as selected')
        path = Path('nominal-list.garns').resolve()
        docs = {path: tree_document(parse_text(source, self.parser), source, str(path))}
        self.assertTrue(Resolver(docs).run()['diagnostics'])
        context = create_components(collect_modules(docs))
        self.assertTrue(any(d.severity is Severity.ERROR for d in context.diagnostics))

    def test_non_deduced_value_patterns_are_ordered_by_evaluated_identity(self):
        for formals, free, pattern, concrete, actual in (
            ('value A:Integer,value B:Integer', 'value N:Integer', 'N,N+1', '1,2', '1,1+1'),
            ('type T,value V:list<list<T>>', 'type U', 'U,[[],[1]]', 'Integer,[[],[1]]', 'Integer,[[],[1]]'),
            ('type T,value V:list<T>', 'type U', 'U,[One]', 'Integer,[1]', 'Integer,[1]'),
            ('type T,value V:T', 'type U', 'U,"a"+"b"', 'Text,"ab"', 'Text,"a"+"b"'),
        ):
            primary = f'alias One=1; module F<{formals}> {{}} '
            partial = f'specialize<{free}> module F<{pattern}> {{}} '
            full = f'specialize module F<{concrete}> {{}} '
            for definitions in (partial+full, full+partial):
                source = primary+definitions+f'export create F<{actual}> as selected'
                with self.subTest(pattern=pattern, definitions=definitions):
                    resolver, context = self.routes(source)
                    expected = source.index('specialize module')
                    symbols = {symbol.uid: symbol for symbol in resolver.symbols}
                    self.assertTrue(resolver.selection_trace)
                    self.assertTrue(all(symbols[t['selected']].node['span']['start'] == expected
                                        for t in resolver.selection_trace))
                    selected = next(item for item in context.objects if item.name == 'selected')
                    self.assertEqual(selected.component.definition.selected_body.syntax['span']['start'], expected)

    def test_public_documentation_examples_parse_and_resolve_together(self):
        text = (Path(__file__).parents[1]/'TEMPLATES.md').read_text(encoding='utf-8')
        source = '\n'.join(re.findall(r'```garns\n(.*?)```', text, re.S))
        self.assertTrue(source)
        self.routes(source)

    def test_pattern_type_context_distinguishes_substitution_from_bad_definitions(self):
        # A valid dependent value pattern can fail under this substitution.
        resolver, context = self.routes('module F<type T,value V:T> {} '
            'specialize<type U> module F<U,"x"> {} export create F<Integer,1> as selected')
        self.assertTrue(resolver.candidate_rejections)
        self.assertTrue(context.candidate_rejections)
        for source in (
            'module F<type T,value V:T> {} specialize module F<Text,1> {} export create F<Integer,1> as selected',
            'module F<value V:Integer> {} specialize<type U> module F<U> {} export create F<1> as selected',
            'module F<type T,value V:T> {} specialize<type U> module F<U,1+"x"> {} export create F<Integer,1> as selected',
        ):
            with self.subTest(source=source):
                path = Path('pattern-context-errors.garns').resolve()
                docs = {path: tree_document(parse_text(source, self.parser), source, str(path))}
                self.assertTrue(Resolver(docs).run()['diagnostics'])
                result = create_components(collect_modules(docs))
                self.assertTrue(any(d.severity is Severity.ERROR for d in result.diagnostics))

    def test_fixed_alias_patterns_receive_the_same_value_type_checks_as_literals(self):
        for typed, alias, good in (('Integer', '"x"', '1'), ('list<Integer>', '["x"]', '[1]')):
            primary = f'module F<value V:{typed}> {{}} '
            specialized = 'specialize module F<Bad> {} '
            for definitions in (primary+specialized, specialized+primary):
                source = f'alias Bad={alias}; '+definitions+f'export create F<{good}> as selected'
                with self.subTest(typed=typed, definitions=definitions):
                    path = Path('alias-pattern.garns').resolve()
                    docs = {path: tree_document(parse_text(source, self.parser), source, str(path))}
                    self.assertTrue(Resolver(docs).run()['diagnostics'])
                    result = create_components(collect_modules(docs))
                    self.assertTrue(any(d.severity is Severity.ERROR for d in result.diagnostics))
                    selected_source = (f'alias Bad={alias}; module Data {{'+definitions+
                        f'public create F<{good}> as selected}} '
                        'world App {public create Data as data} create App as app build mainBuild {world app}')
                    docs = {path: tree_document(parse_text(selected_source, self.parser), selected_source, str(path))}
                    _, report, _ = analyze_resolved(docs, path)
                    self.assertTrue(report['diagnostics'])
        self.routes('alias One=1; module F<value V:Integer> {} '
                    'specialize module F<One> {} export create F<1> as selected')
        self.routes('module F<value V:Integer>; '
                    'specialize<value N:Integer> module F<N> {} export create F<1> as selected')
        self.routes('alias TextValue="x"; module F<type T,value V:T> {} '
                    'specialize<type U> module F<U,TextValue> {} export create F<Integer,1> as selected')

    def test_large_literal_and_computed_integer_values_bind_exactly_in_both_routes(self):
        computed = '*'.join(['9999999999']*450)
        for expression, expected in (('9'*4301, 10**4301-1),
                                     (computed, (10**10-1)**450)):
            with self.subTest(kind='product' if '*' in expression else 'literal'):
                resolver, context = self.routes('module M<value V:Integer> {} '
                    'export create M<'+expression+'> as selected')
                component, = resolver.components.values()
                actual, = component.env.values()
                self.assertEqual(actual.symbol.constant.value, expected)
                self.assertIsInstance(actual.symbol.uid, str)
                selected = next(item for item in context.objects if item.name == 'selected')
                binding, = selected.component.definition.environment.bindings.values()
                self.assertEqual(binding.argument.value.value, expected)

    def test_large_integer_identity_is_exact_recursive_and_visible_in_selected_graph(self):
        large = (10**10-1)**450
        path = Path('large-identity.garns').resolve()
        def identity(value):
            return Symbol('constant', 'value', {}, path, None, constant=value).uid
        self.assertEqual(identity(IntegerValue(large)), identity(IntegerValue(pow(10**10-1, 450))))
        self.assertNotEqual(identity(IntegerValue(large)), identity(IntegerValue(large+1)))
        nested = ListValue(('list', ValueKind.INTEGER),
                           (ListValue(ValueKind.INTEGER, (IntegerValue(large),)),))
        equal_nested = ListValue(('list', ValueKind.INTEGER),
                                 (ListValue(ValueKind.INTEGER, (IntegerValue(pow(10**10-1, 450)),)),))
        self.assertEqual(identity(nested), identity(equal_nested))
        self.assertNotEqual(identity(nested), identity(IntegerValue(large)))
        computed = '*'.join(['9999999999']*450)
        source = ('module Data<value Values:list<Integer>> {public record Row {Id:Integer} '
                  'public resource Rows of Row {identity(Id) supplied}} '
                  'world App {public create Data<['+computed+']> as data} '
                  'create App as app build mainBuild {world app}')
        docs = {path: tree_document(parse_text(source, self.parser), source, str(path))}
        world = from_documents(docs, path).world('App')
        rows, = world.resources()
        _, value = rows.bindings[0]
        self.assertEqual(value.constant_value.items[0].value, large)
        self.assertEqual(rows.identity, world.resources()[0].identity)
        self.assertIsInstance(hash(value.identity), int)

    def test_visitor_exposes_values_aliases_and_authored_requires_tree(self):
        source = ('module Data<value Limit:Integer,value Label:Text,value Numbers:list<Integer>> {'
                  'public intent Name:Text requires length($)<=Limit '
                  'public alias NameAlias=Name; public alias Setting=Label; '
                  'public alias Items<type T>=list<T>; '
                  'public record Row {Id:Integer name:NameAlias numbers:Items<Integer>} '
                  'public resource Rows of Row {identity(Id) supplied}} '
                  'world App {public create Data<1+2,"e"+"\\u0301",[1,2]> as data} '
                  'create App as app build mainBuild {world app}')
        path = Path('visitor-acceptance.garns').resolve()
        document = tree_document(parse_text(source, self.parser), source, str(path))
        world = from_documents({path: document}, path).world('App')
        rows, = world.resources()
        actuals = {formal.name: actual.constant_value for formal, actual in rows.bindings}
        self.assertEqual(actuals, {'Limit': IntegerValue(3), 'Label': StringValue('\u00e9'),
                                  'Numbers': ListValue(ValueKind.INTEGER, (IntegerValue(1), IntegerValue(2)))})
        aliases = {item.name: item for item in world.declarations() if item.kind == 'name_alias'}
        self.assertEqual(aliases['NameAlias'].path, ('app', 'data', 'NameAlias'))
        self.assertEqual(aliases['NameAlias'].alias_target.identity, world.find(('data', 'Name')).identity)
        self.assertEqual(aliases['Setting'].alias_target.constant_value, StringValue('\u00e9'))
        self.assertIsNone(aliases['Items'].alias_target)
        self.assertEqual(world.find(('data', 'Setting')).constant_value, StringValue('\u00e9'))
        numbers = next(field for field in rows.fields() if field.name == 'numbers')
        self.assertEqual(numbers.declared_type.name, 'Items')
        self.assertEqual(numbers.declared_type.alias_target.name, 'list')
        self.assertEqual([argument.name for argument in numbers.declared_type.arguments], ['Integer'])
        self.assertEqual([argument.name for argument in numbers.declared_type.alias_target.arguments], ['Integer'])
        names = []
        class Names(ExpressionVisitor):
            def visit_name(self, expression):
                names.append(expression)
                super().visit_name(expression)
        requirement, = world.find(('data', 'Name')).requires
        requirement.accept(Names())
        limit, = [node for node in names if node.referenced_declaration.name == '<constant>']
        self.assertIsInstance(limit, NameExpression)
        self.assertEqual(limit.referenced_declaration.constant_value, IntegerValue(3))
        self.assertEqual(requirement.syntax_kind, 'comparison')
        self.assertIn('Limit', str(requirement.syntax))
        with self.assertRaises(TypeError):
            requirement.syntax['node'] = 'number'


if __name__ == '__main__':
    unittest.main()
