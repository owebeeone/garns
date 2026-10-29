"""Small parser-free smoke implementations of the graph ABCs."""
import unittest
from garns.resolved_graph import Field, Resource, World, ResolvedGraph
from garns.backends.postgresql.probe import Column, Table, ForeignKey, generate, quote, Index


class StaticField(Field):
    name = "Id"
    kind = "field"
    path = ("App", "Rows", "Id")
    bindings = ()
    origin = None
    declared_type = None
    identity = "Id"


class StaticResource(Resource):
    name = "Rows"
    kind = "target"
    path = ("App", "Rows")
    bindings = ()
    origin = None
    row_type = None
    identity_paths = (("Id",),)
    def __init__(self, identity):
        self._identity = identity
    @property
    def identity(self):
        return self._identity
    def fields(self):
        return (StaticField(),)
    def constraints(self):
        return ()


class StaticWorld(World):
    identity = "world"
    name = "App"
    kind = "world"
    path = ("App",)
    bindings = ()
    origin = None
    def declarations(self):
        return (StaticResource("A"), StaticResource("B"))
    def find(self, path_components):
        for item in self.declarations():
            if item.identity == path_components[0]:
                return item
        raise LookupError(path_components)


class StaticGraph(ResolvedGraph):
    def worlds(self):
        return (StaticWorld(),)


class ProbeTests(unittest.TestCase):
    def tables(self):
        return tuple(Table(n, "public", n, (Column("Id", "Id", "bigint", False),), ("Id",))
                     for n in ("A", "B"))
    def test_static_explorer(self):
        world = StaticGraph().world("App")
        self.assertEqual([r.identity for r in world.resources()], ["A", "B"])
        self.assertEqual(world.find(("A",)).fields()[0].name, "Id")
    def test_cycles_emit_after_all_tables(self):
        fks = (ForeignKey("A", "B", "AB", ("Id",), ("Id",)),
               ForeignKey("B", "A", "BA", ("Id",), ("Id",)))
        sql = generate(StaticWorld(), self.tables(), fks)
        self.assertLess(sql.index('CREATE TABLE "public"."B"'), sql.index('ALTER TABLE'))
        self.assertEqual(sql.count("FOREIGN KEY"), 2)
        self.assertEqual(sql, generate(StaticWorld(), tuple(reversed(self.tables())), tuple(reversed(fks))))
    def test_missing_mapping_is_rejected(self):
        with self.assertRaises(ValueError):
            generate(StaticWorld(), self.tables()[:1])
    def test_identifiers_are_quoted(self):
        self.assertEqual(quote('A"B'), '"A""B"')
        with self.assertRaises(ValueError):
            quote("x" * 64)

    def test_index_follows_table(self):
        sql = generate(StaticWorld(), self.tables(), indexes=(Index("A", "A_lookup", ("Id",)),))
        self.assertLess(sql.index('CREATE TABLE "public"."B"'), sql.index('CREATE INDEX'))
        self.assertIn('CREATE INDEX "A_lookup" ON "public"."A" ("Id");', sql)

    def test_real_garns_resource_to_sql(self):
        import test_frontend as fixtures
        from pathlib import Path
        from garns.resolved_graph import from_documents
        source = ("module Data {public record Row {Id:Integer} "
                  "public resource Rows of Row {identity(Id) supplied}} "
                  "world App {public create Data as data} create App as app "
                  "build mainBuild {world app}")
        parser = fixtures.syntax.make_parser()
        entry = Path('/virtual/main.garns')
        doc = fixtures.syntax.tree_document(fixtures.syntax.parse_text(source, parser), source, str(entry))
        graph = from_documents({entry: doc}, entry)
        world = graph.world('App')
        resource, = world.resources()
        field, = resource.fields()
        self.assertEqual(resource.path, ('app', 'data', 'Rows'))
        self.assertEqual(resource.identity_paths, (('Id',),))
        self.assertEqual(field.declared_type.name, 'Integer')
        table = Table(resource.identity, 'public', resource.name,
                      (Column(field.identity, field.name, 'numeric', False),), ('Id',))
        sql = generate(world, (table,))
        self.assertIn('CREATE TABLE "public"."Rows"', sql)

    def test_garns_to_postgresql_golden(self):
        from pathlib import Path
        from garns.resolved_graph import resolve_garns
        root = Path(__file__).parent / 'data/postgresql_probe'
        world = resolve_garns(root / 'main.garns').world('App')
        resource, = world.resources()
        field, = resource.fields()
        table = Table(resource.identity, 'public', resource.name,
                      (Column(field.identity, field.name, 'numeric', False),), ('Id',))
        self.assertEqual(generate(world, (table,)), (root / 'expected.sql').read_text())

    def test_flat_boolean_chain_lowers_without_artificial_source_nesting(self):
        from pathlib import Path
        from garns import make_parser, parse_text, tree_document
        from garns.resolved_graph import from_documents
        from garns.backends.postgresql.probe.expressions import lower_expression
        condition = ' or '.join(['false']*248+['true'])
        source = ('module Data {public intent Flag:Boolean requires '+condition+'} '
                  'world App {public create Data as data} create App as app build mainBuild {world app}')
        path = Path('flat-boolean-sql.garns').resolve()
        document = tree_document(parse_text(source, make_parser()), source, str(path))
        runtime, = from_documents({path: document}, path).world('App').find(('data', 'Flag')).requires
        self.assertEqual(len(runtime.children), 497)
        sql = lower_expression(runtime)
        self.assertEqual(sql.count(' OR '), 248)
        self.assertIn('TRUE', sql)
        self.assertEqual(sql.count('FALSE'), 248)

    def test_predicate_call_retains_definition(self):
        import test_frontend as fixtures
        from pathlib import Path
        from garns.resolved_graph import from_documents, ExpressionVisitor
        source = ('module Data {public predicate IsLong(text:Text)=length(text)>3 '
                  'public intent Label:Text requires IsLong($) '
                  'public record Row {Id:Integer label:Label} '
                  'public resource Rows of Row {identity(Id) supplied}} '
                  'world App {public create Data as data} create App as app '
                  'build mainBuild {world app}')
        parser = fixtures.syntax.make_parser()
        entry = Path('/virtual/main.garns')
        doc = fixtures.syntax.tree_document(fixtures.syntax.parse_text(source, parser), source, str(entry))
        world = from_documents({entry: doc}, entry).world('App')
        predicate = world.find(('data', 'IsLong'))
        calls = []
        class Calls(ExpressionVisitor):
            def visit_call(self, expression):
                calls.append(expression.callee)
                super().visit_call(expression)
        world.find(('data', 'Label')).requires[0].accept(Calls())
        self.assertEqual([call.identity for call in calls], [predicate.identity])
        self.assertIsNotNone(calls[0].body)
        from garns.backends.postgresql.probe.expressions import lower_expression
        sql = lower_expression(world.find(('data', 'Label')).requires[0], validation_input='label')
        self.assertEqual(sql, '((char_length("label") > 3::numeric))')

    def boolean_requirement(self, expression):
        from pathlib import Path
        from garns.parser import parse_document
        from garns.resolved_graph import from_documents
        source = ('module Data {public intent Flag:Boolean requires '+expression+'} '
                  'world App {public create Data as data} create App as app '
                  'build mainBuild {world app}')
        entry = Path('/virtual/native-boolean.garns')
        graph = from_documents({entry: parse_document(source, str(entry))}, entry)
        return graph.world('App').find(('data', 'Flag')).requires[0]

    def test_native_boolean_chain_preserves_sql_precedence(self):
        from garns.backends.postgresql.probe.expressions import lower_expression
        cases = {'true or false and false': '(TRUE OR (FALSE AND FALSE))',
                 'true and false or true and false': '((TRUE AND FALSE) OR (TRUE AND FALSE))',
                 '(true or false) and false': '(((TRUE OR FALSE)) AND FALSE)'}
        for source, expected in cases.items():
            with self.subTest(source=source):
                self.assertEqual(lower_expression(self.boolean_requirement(source)), expected)

    def test_native_unsupported_boolean_and_arithmetic_fail_explicitly(self):
        from garns.backends.postgresql.probe.expressions import lower_expression
        from garns.backends.postgresql.probe.ddl import ProbeUnsupported
        for source in ('true implies false', '1/1 == 1'):
            with self.subTest(source=source):
                with self.assertRaises(ProbeUnsupported):
                    lower_expression(self.boolean_requirement(source))

    def test_two_worlds_keep_owned_resources_separate(self):
        import test_frontend as fixtures
        from pathlib import Path
        from garns.resolved_graph import from_documents
        source = ('module Data {public record Row {Id:Integer} '
                  'public resource Rows of Row {identity(Id) supplied}} '
                  'world First {public create Data as data} '
                  'world Second {public create Data as data} '
                  'create First as first create Second as second '
                  'build mainBuild {world first} deployment mainDeployment {world second}')
        parser = fixtures.syntax.make_parser()
        entry = Path('/virtual/main.garns')
        doc = fixtures.syntax.tree_document(fixtures.syntax.parse_text(source, parser), source, str(entry))
        graph = from_documents({entry: doc}, entry)
        left, = graph.world('First').resources()
        right, = graph.world('Second').resources()
        self.assertNotEqual(left.identity, right.identity)
        self.assertEqual(left.path, ('first', 'data', 'Rows'))
        self.assertEqual(right.path, ('second', 'data', 'Rows'))

    def test_two_worlds_share_provider_without_recreation(self):
        import test_frontend as fixtures
        from pathlib import Path
        from garns.resolved_graph import from_documents
        source = ('module Data {public record Row {Id:Integer} '
                  'public resource Rows of Row {identity(Id) supplied}} '
                  'create Data as sharedData '
                  'world First {public shared inherit sharedData} '
                  'world Second {public shared inherit sharedData} '
                  'create First as first create Second as second '
                  'build mainBuild {world first} deployment mainDeployment {world second}')
        parser = fixtures.syntax.make_parser()
        entry = Path('/virtual/main.garns')
        doc = fixtures.syntax.tree_document(fixtures.syntax.parse_text(source, parser), source, str(entry))
        graph = from_documents({entry: doc}, entry)
        left, = graph.world('First').resources()
        right, = graph.world('Second').resources()
        self.assertEqual(left.identity, right.identity)
        self.assertEqual(left.path, ('sharedData', 'Rows'))

    def test_expression_to_postgresql_golden(self):
        from pathlib import Path
        from garns.resolved_graph import resolve_garns
        from garns.backends.postgresql.probe import Check
        root = Path(__file__).parent / 'data/postgresql_expressions'
        world = resolve_garns(root / 'main.garns').world('App')
        resource, = world.resources()
        fields = resource.fields()
        table = Table(resource.identity, 'public', 'Rows',
                      tuple(Column(f.identity, f.name, 'numeric' if f.name == 'Id' else 'text', False)
                            for f in fields), ('Id',))
        check = Check(resource.identity, 'label_length',
                      world.find(('data', 'Label')).requires[0], 'label')
        self.assertEqual(generate(world, (table,), checks=(check,)), (root / 'expected.sql').read_text())

    def test_renamer_round_trip_and_explicit_path_reconciliation(self):
        from pathlib import Path
        import test_renamer_mapping as mapping
        from garns.parser import tree_document, parse_text
        from garns.resolved_graph import from_documents
        helper = mapping.RenamerMappingTests()
        helper.parser = mapping.make_parser()
        source = mapping.SOURCE.replace('    public create Data::<Integer> as right', '')
        accepted = helper.accepted(source)
        initial = helper.analyze(source, accepted)
        self.assertTrue(initial['complete'], initial['diagnostics'])
        old_entries = initial['renamer_proposals'][0]['entries']
        def lower(current_source, current_names):
            docs = {}
            for filename, text in [('main.garns', current_source), ('names.garns', current_names)]:
                path = Path('/virtual') / filename
                docs[path] = tree_document(parse_text(text, helper.parser), text, str(path))
            world = from_documents(docs, Path('/virtual/main.garns')).world('App')
            resource, = world.resources()
            prefix = 'mainDeployment.' + '.'.join(resource.path)
            entries = helper.analyze(current_source, current_names)['renamer_proposals'][0]['entries']
            by_path = {e['path']: e for e in entries}
            columns = tuple(Column(f.identity, by_path[prefix+'.'+f.name]['value'],
                                   'text', False) for f in resource.fields())
            table = Table(resource.identity, 'public', by_path[prefix]['value'], columns,
                          (by_path[prefix+'.id']['value'],))
            return generate(world, (table,))
        old_sql = lower(source, accepted)
        moved = source.replace(' as left', ' as renamed')
        broken = helper.analyze(moved, accepted)
        self.assertIn('E_RENAMER_PATH', helper.codes(broken))
        entries = broken['renamer_proposals'][0]['entries']
        self.assertEqual(len([e for e in entries if e['state'] == 'unresolved']), 3)
        self.assertEqual(len([e for e in entries if e['state'] == 'unmapped']), 3)
        # This replacement is the explicit user decision in this test, not inference.
        reconciled = accepted.replace('.left.', '.renamed.')
        fixed = helper.analyze(moved, reconciled)
        self.assertTrue(fixed['complete'], fixed['diagnostics'])
        new_entries = fixed['renamer_proposals'][0]['entries']
        self.assertEqual({(e['object'], e['value']) for e in old_entries},
                         {(e['object'], e['value']) for e in new_entries})
        self.assertEqual(old_sql, lower(moved, reconciled))
