"""Promoted type contexts admit nested native optional argument roles."""
import unittest
from garns.parser import parse_document
from garns._snapshot import snapshots
from garns.resolved_graph import from_graph_json

class NativeTypeRoleTests(unittest.TestCase):
    def field_type(self, source, owner='M'):
        # Check the original library first, then exercise the bound record in a world.
        def documents(text):
            return snapshots({'types.garns': parse_document(text, 'types.garns')})

        self.assertEqual(documents(source).check()['diagnostics'], [])
        creation = 'create M as x'
        if owner == 'x':
            source, creation = source.split(' create ', 1)
            creation = 'create ' + creation
        program = (source + ' world App {public ' + creation + '} '
                   'create App as app build mainBuild {world app}')
        graph = documents(program).checked_graph('types.garns')

        def shape(ref):
            return ref.name, tuple(shape(argument) for argument in ref.arguments)

        def inspect(candidate):
            world, = candidate.worlds()
            field, = world.find(['x', 'R']).fields()
            self.assertEqual(field.name, 'xs')
            return shape(field.declared_type)

        live = inspect(graph)
        self.assertEqual(inspect(from_graph_json(graph.to_json())), live)
        return live

    def test_prefix_optional_inside_application_actual(self):
        self.assertEqual(self.field_type('module M{record R{xs:list[optional Text]}}'),
                         ('list',(('optional',(('Text',()),)),)))

    def test_nested_optional_application_and_prefix(self):
        self.assertEqual(self.field_type('module M{record R{xs:optional[list[optional Text]]}}'),
                         ('optional',(('list',(('optional',(('Text',()),)),)),)))

    def test_forwarded_and_default_type_bindings_preserve_optional(self):
        for source in ['module M[type T]{record R{xs:list[optional T]}} create M[Text] as x',
                       'module M[type T=list[optional Text]]{record R{xs:T}} create M as x']:
            with self.subTest(source=source):
                self.assertEqual(self.field_type(source,'x'),
                                 ('list',(('optional',(('Text',()),)),)))

if __name__=='__main__':
    unittest.main()
