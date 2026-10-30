"""Offline syntax migration preserves comparisons and generated fixture intent."""
import unittest
from tools.migrate_square_brackets import migrate_source, migrate_python
from garns import parse_document


class SquareBracketMigrationTests(unittest.TestCase):
    def test_header_comment_trivia_keeps_bytes_and_parses(self):
        sources = (
            'module F// comment\n<type T> {}',
            'module // F::<misleading>\n F // header\n<type T> {}',
            'module F<type T> {} specialize // before header\n<type U> module F::<list::<U>> {}',
            'module M {recipe // keyword\nread // mode\nR // name\n<type T> {returns {true}}}',
        )
        for source in sources:
            migrated = migrate_source(source)
            self.assertNotEqual(migrated, source)
            for line in source.splitlines():
                if '//' in line:
                    self.assertIn(line[line.index('//'):], migrated)
            for engine in ('python', 'native'):
                with self.subTest(source=source, engine=engine):
                    parse_document(migrated, 'migrated.garns', engine=engine)
        self.assertEqual(migrate_source(sources[0]), 'module F// comment\n[type T] {}')

    def test_comparisons_strings_and_comments_are_not_templates(self):
        source = 'module F<type T> {predicate P(value:Integer)=x < value; alias label="F::<T>"} // F::<T>'
        expected = source.replace('F<type T>', 'F[type T]')
        self.assertEqual(migrate_source(source), expected)

    def test_nested_and_comparison_actuals(self):
        source = 'create F::<G::<Integer>,(n > 2)> as x'
        self.assertEqual(migrate_source(source), 'create F[G[Integer],(n > 2)] as x')

    def test_dynamic_header_and_empty_argument_fragment(self):
        source = ('a="F::<"+x+">"\n'
                  'b=f"module F<{formals}> {{}} create F::<{actual}> as x"\n'
                  'c=prefix+""+suffix\n')
        migrated = migrate_python(source)
        namespace = dict(x='Integer', formals='type T', actual='Integer', prefix='P', suffix='S')
        exec(compile(migrated, '<synthetic fixture>', 'exec'), {}, namespace)
        self.assertEqual(namespace['a'], 'F[Integer]')
        self.assertEqual(namespace['b'], 'module F[type T] {} create F[Integer] as x')
        self.assertEqual(namespace['c'], 'PS')


if __name__ == '__main__':
    unittest.main()
