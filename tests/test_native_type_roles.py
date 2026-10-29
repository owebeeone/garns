"""Promoted type contexts admit nested native optional argument roles."""
from pathlib import Path
import unittest
from garns.parser import parse_document
from garns.frontend.resolver import Resolver
from garns.frontend.templates import canonical

class NativeTypeRoleTests(unittest.TestCase):
    def field_type(self, source, owner='M'):
        path=Path('native-types-synthetic.garns').resolve()
        resolver=Resolver({path:parse_document(source,str(path))})
        self.assertEqual(resolver.run()['diagnostics'],[])
        scope=resolver.files[path]
        definition=resolver.dereference(scope.names[owner],scope,scope.names[owner].symbol.node)
        record=resolver.member(definition,'R',scope,definition.symbol.node)
        field=resolver.member(record,'xs',scope,record.symbol.node)
        typed=canonical(resolver,resolver.value_type(field,scope,field.symbol.node))
        def shape(ref):
            return (ref.symbol.name,tuple(shape(argument)for argument in ref.args))
        return shape(typed)

    def test_prefix_optional_inside_application_actual(self):
        self.assertEqual(self.field_type('module M{record R{xs:list::<optional Text>}}'),
                         ('list',(('optional',(('Text',()),)),)))

    def test_nested_optional_application_and_prefix(self):
        self.assertEqual(self.field_type('module M{record R{xs:optional::<list::<optional Text>>}}'),
                         ('optional',(('list',(('optional',(('Text',()),)),)),)))

    def test_forwarded_and_default_type_bindings_preserve_optional(self):
        for source in ['module M<type T>{record R{xs:list::<optional T>}} create M::<Text> as x',
                       'module M<type T=list::<optional Text>>{record R{xs:T}} create M as x']:
            with self.subTest(source=source):
                self.assertEqual(self.field_type(source,'x'),
                                 ('list',(('optional',(('Text',()),)),)))

if __name__=='__main__':
    unittest.main()
