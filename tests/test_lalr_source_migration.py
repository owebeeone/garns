import unittest

from tools.migrate_lalr_source import control_parser, migrate_source
from tools.migrate_square_brackets import migrate_source as square_brackets

from garns.parser import parse_document

class LALRSourceMigrationTests(unittest.TestCase):

    @classmethod

    def setUpClass(cls):

        cls.control = control_parser()

    def test_formals_comments_strings_and_comparisons_preserved(self):

        source = 'module F<type T,value N:Integer>{public alias A=List<T>; public alias x="F<T>";} // F<T>\ncreate F<Integer,(1 < 2)> as x'

        migrated, offsets = migrate_source(source, self.control)

        self.assertEqual(migrated, source.replace('List<T>', 'List::<T>').replace('F<Integer,', 'F::<Integer,'))

        self.assertEqual(len(offsets), 2)

        parse_document(square_brackets(migrated))

    def test_nested_applications_and_module_family_headers(self):

        source = 'module F<module Family<type T>>{} create F<List<Integer>> as x'

        migrated, offsets = migrate_source(source, self.control)

        self.assertEqual(migrated, 'module F<module Family<type T>>{} create F::<List::<Integer>> as x')

        self.assertEqual(len(offsets), 2)

        parse_document(square_brackets(migrated))

    def test_genuine_comparison_application_ambiguity_requires_review(self):

        for source in ['alias A=A<B>-C;', 'alias A=Forward<M>(1);']:

            with self.subTest(source=source), self.assertRaisesRegex(ValueError, 'ambiguity'):

                migrate_source(source, self.control)

    def test_python_static_fixtures_preserve_unicode_and_dynamic_fragments(self):

        import ast

        import tempfile

        from pathlib import Path

        from tools.migrate_lalr_python_fixtures import migrate_python

        text = ('label="\u00e9"; source="module F<type T>{} create F<Integer> as x"; sentinel=17\n'

                'dynamic=f"create F<{actual}> as x"\n')

        with tempfile.TemporaryDirectory() as folder:

            path=Path(folder)/'fixture.py'

            path.write_text(text,encoding='utf-8')

            migrated,count=migrate_python(path,self.control)

        self.assertEqual(count,1)

        self.assertIn('F::<Integer>',migrated)

        self.assertIn('module F<type T>',migrated)

        self.assertIn('sentinel=17',migrated)

        self.assertIn('dynamic=f"create F<{actual}> as x"',migrated)

        ast.parse(migrated)

if __name__ == '__main__':

    unittest.main()

