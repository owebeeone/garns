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
