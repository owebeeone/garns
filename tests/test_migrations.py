"""Pure migration model validation; never opens a database."""
from dataclasses import replace
import unittest
from garns.migrations import Column, MigrationError, Snapshot, Table, Token, plan
from migration_support import snapshot, table


class ModelTests(unittest.TestCase):
    def test_round_trip_canonical_order_and_hash_domains(self):
        a, b = table(), table('user', 'users')
        first = snapshot(tables=(a, b))
        second = snapshot(tables=(b, a))
        self.assertEqual(first.dumps(), second.dumps())
        self.assertEqual(Snapshot.loads(first.dumps()), first)
        self.assertEqual(first.token, second.token)
        changed_revision = replace(first, revision='v2')
        self.assertNotEqual(first.token.revision, changed_revision.token.revision)
        self.assertEqual(first.token.physical, changed_revision.token.physical)
        seeded = snapshot(tables=(replace(a, seeds=((1, 'other'),)), b))
        self.assertNotEqual(first.token.revision, seeded.token.revision)
        self.assertEqual(first.token.physical, seeded.token.physical)

    def test_rejects_unknown_noncanonical_saved_format(self):
        text = snapshot().dumps()
        for broken in ['{}', text+' ', text.replace('garns-physical-v1', 'future'),
                       text.replace('"primary":true', '"primary":1')]:
            with self.subTest(broken=broken), self.assertRaises(MigrationError):
                Snapshot.loads(broken)

    def test_identifiers_duplicate_ids_and_names(self):
        for name in ['bad";DROP TABLE x;', '_garns_state', 'sqlite_users', '', 'two words']:
            with self.subTest(name=name), self.assertRaises(MigrationError):
                table(name=name)
        for tables in [(table(), table()), (table(), table('other', 'COMPANIES'))]:
            with self.assertRaises(MigrationError):
                snapshot(tables=tables)
        with self.assertRaises(MigrationError):
            Table('x', 'xs', (Column('Id', 'TEXT', primary=True), Column('id', 'TEXT')))

    def test_seed_types_keys_and_presence(self):
        for rows in [((True, 'x'),), ((2**63, 'x'),), ((1, None),), ((1, 'x'), (1, 'y')),
                     ((1,),), ((None, 'x'),), ((1, 2),)]:
            with self.subTest(rows=rows), self.assertRaises(MigrationError):
                table(seeds=rows)
        for columns in [(), (Column('a', 'TEXT'),),
                        (Column('a', 'TEXT', primary=True), Column('b', 'TEXT', primary=True))]:
            with self.assertRaises(MigrationError):
                Table('x', 'xs', columns)
        nullable = Table('x', 'xs', (Column('id', 'TEXT', primary=True),
                                    Column('value', 'TEXT', nullable=True)), (('x', None),))
        self.assertIsNone(nullable.seeds[0][1])

    def test_only_supported_transitions_are_classified(self):
        first = snapshot()
        self.assertEqual(plan(None, first).kind, 'bootstrap')
        self.assertEqual(plan(first, first).kind, 'noop')
        self.assertEqual(plan(first, replace(first, revision='v2')).kind, 'null')
        added = snapshot('v2', (table(), table('user', 'users')))
        self.assertEqual(plan(first, added).kind, 'additive')
        for next_state in [snapshot('v2', ()), snapshot('v2', (table(name='new_name'),)),
                           snapshot('v2', (table(seeds=((2, 'different'),)),)),
                           replace(first, binding='production/crm'),
                           snapshot('v2', (replace(table(), columns=(Column('id', 'TEXT', primary=True),
                                                                    Column('name', 'TEXT')),
                                                   seeds=(('1', 'initial'),)),))]:
            with self.subTest(next_state=next_state), self.assertRaises(MigrationError):
                plan(first, next_state)


if __name__ == "__main__":
    unittest.main()
