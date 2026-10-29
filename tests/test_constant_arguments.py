"""Both frontend binding routes consume the same canonical constant values."""
from pathlib import Path
import unittest
from garns.parser import make_parser, parse_text, tree_document
from garns.frontend.resolver import Resolver
from garns.frontend.module_collector import collect_modules
from garns.frontend.module_creation import create_components
from garns.frontend.instantiation_context import Severity
from garns.values import IntegerValue, StringValue


class ConstantArgumentTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.parser = make_parser()

    def routes(self, source):
        path = Path('constant-arguments.garns').resolve()
        doc = tree_document(parse_text(source, self.parser), source, str(path))
        resolver = Resolver({path: doc})
        report = resolver.run()
        self.assertEqual(report['diagnostics'], [], report['diagnostics'])
        collection = collect_modules({path: doc})
        self.assertTrue(collection.passed, collection.diagnostics)
        context = create_components(collection)
        self.assertEqual([d for d in context.diagnostics if d.severity is Severity.ERROR], [])
        return resolver, context

    def test_integer_and_string_constant_expressions(self):
        for typed, expression, expected in [('Integer', '1+2*3', IntegerValue(7)),
                                             ('Text', '"crm"+"_sales"', StringValue('crm_sales'))]:
            with self.subTest(typed=typed):
                r, context = self.routes('module M<value V:'+typed+'> {} export create M<'+expression+'> as x')
                component = r.components[next(iter(r.components))]
                self.assertEqual(next(iter(component.env.values())).symbol.constant, expected)
                selected = next(i for i in context.objects if i.name == 'x')
                argument = next(iter(selected.component.definition.environment.bindings.values())).argument
                self.assertEqual(argument.value, expected)

    def test_generic_type_arguments_still_parse_unambiguously(self):
        self.routes('module M<type T> {} export create M<list<Text>> as x')

    def test_expected_types_defaults_and_dependent_constraints(self):
        for source in (
            'module M<value V:list<Integer>> {} export create M<[]> as x',
            'module M<value V:list<Integer> = []> {} export create M as x',
            'module M<value V:list<list<Integer>>> {} export create M<[[],[]]> as x',
            'module M<type T,value V:T> {} export create M<Integer,1> as x',
            'module M<type T,value V:T> {} export create M<Text,"x"> as x',
            'module M<type T,value V:list<T>> {} export create M<Integer,[]> as x',
            'module M<type T,value V:T=1> {} export create M<Integer> as x',
            'module Inner<value V:Integer> {} module Outer<value N:Integer> '
            '{create Inner<N+1> as nested} export create Outer<2> as x',
            'module Outer<type T> {module Inner<value V:list<T>> {} '
            'create Inner<[]> as nested} export create Outer<Integer> as x',
        ):
            with self.subTest(source=source):
                self.routes(source)

    def test_typed_source_errors_in_both_consumers(self):
        for expression in ('[1]+[2]', '[1]+1', '[1,"x"]'):
            source = 'module M<value V:list<Integer>> {} export create M<'+expression+'> as x'
            with self.subTest(expression=expression):
                path = Path('constant-errors.garns').resolve()
                doc = tree_document(parse_text(source, self.parser), source, str(path))
                report = Resolver({path: doc}).run()
                self.assertTrue(report['diagnostics'])
                self.assertFalse(any(d['code'] == 'E_INTERNAL' for d in report['diagnostics']))
                context = create_components(collect_modules({path: doc}))
                self.assertTrue(any(d.severity is Severity.ERROR for d in context.diagnostics))

    def test_shared_core_is_called_by_both_consumers(self):
        from unittest.mock import patch
        from garns.frontend import template_core
        with patch.object(template_core, 'bind_formals', wraps=template_core.bind_formals) as bind:
            with patch.object(template_core, 'accepts_kind', wraps=template_core.accepts_kind) as kinds:
                self.routes('module M<value V:Integer=1> {} export create M as x')
        self.assertGreaterEqual(bind.call_count, 2)
        self.assertGreaterEqual(kinds.call_count, 2)

    def test_shared_pattern_and_ordering_owners(self):
        from unittest.mock import patch
        from garns.frontend import template_core
        with patch.object(template_core, 'match_pattern', wraps=template_core.match_pattern) as match:
            with patch.object(template_core, 'most_specific', wraps=template_core.most_specific) as select:
                self.routes('module M<type T> {} specialize module M<Text> {} '
                            'export create M<Text> as x')
        self.assertGreaterEqual(match.call_count, 2)
        self.assertGreaterEqual(select.call_count, 2)

    def test_reference_intent_and_record_use_shared_binding_owner(self):
        from unittest.mock import patch
        from garns.frontend import template_core
        source = ('module Data {public intent B<value N:Integer>:Integer requires $>=N '
                  'public record R<type T> {id:T} '
                  'public record Row {item:R<B<1+2>>}} create Data as data')
        path = Path('constant-declarations.garns').resolve()
        doc = tree_document(parse_text(source, self.parser), source, str(path))
        with patch.object(template_core, 'bind_formals', wraps=template_core.bind_formals) as bind:
            report = Resolver({path:doc}).run()
        self.assertEqual(report['diagnostics'], [], report['diagnostics'])
        self.assertGreaterEqual(bind.call_count, 3)
