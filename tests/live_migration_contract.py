"""Shared live-engine contract; imported only by explicit DB suites."""
from dataclasses import replace
from garns.migrations import MigrationError, Snapshot, Token, Column, Table
from migration_support import snapshot, table


class SharedLiveContract:
    def test_bootstrap_null_additive_and_no_seed_replay(self):
        first = snapshot()
        self.assertEqual(self.runner.apply(first, bootstrap=True).kind, 'bootstrap')
        self.assertEqual(self.values('companies'), [(1, 'initial')])
        self.update_name('companies', 'user change')
        self.assertEqual(self.runner.apply(first, expected=first.token).kind, 'noop')
        null = replace(first, revision='v2')
        self.assertEqual(self.runner.apply(null, expected=first.token).kind, 'null')
        added = snapshot('v3', (table(), table('user', 'users')))
        self.assertEqual(self.runner.apply(added, expected=null.token).mappings,
                         (('company', 'companies'), ('user', 'users')))
        self.assertEqual(self.values('companies'), [(1, 'user change')])
        self.assertEqual(self.values('users'), [(1, 'initial')])
        self.runner.check(added.token)

    def test_missing_wrong_and_stale_baselines_are_errors(self):
        first = snapshot()
        with self.assertRaises(MigrationError):
            self.runner.apply(first)
        self.runner.apply(first, bootstrap=True)
        for token in [None, replace(first.token, revision='bad'), replace(first.token, binding='other')]:
            with self.assertRaises(MigrationError):
                self.runner.apply(replace(first, revision='v2'), expected=token)
        with self.assertRaises(MigrationError):
            self.runner.apply(first, bootstrap=True)
        next_state = replace(first, revision='v2')
        self.runner.apply(next_state, expected=first.token)
        with self.assertRaises(MigrationError):
            self.runner.check(first.token)

    def test_removal_rename_and_seed_replacement_are_unsupported(self):
        first = snapshot()
        self.runner.apply(first, bootstrap=True)
        for next_state in [snapshot('v2', ()), snapshot('v2', (table(name='new_name'),)),
                           snapshot('v2', (table(seeds=((2, 'replacement'),)),))]:
            with self.assertRaises(MigrationError):
                self.runner.apply(next_state, expected=first.token)
        self.runner.check(first.token)

    def test_schema_drift_is_rejected(self):
        first = snapshot()
        self.runner.apply(first, bootstrap=True)
        self.add_drift()
        with self.assertRaises(MigrationError):
            self.runner.check(first.token)

    def test_guarded_application_error_rolls_back(self):
        first = snapshot()
        self.runner.apply(first, bootstrap=True)
        with self.assertRaises(RuntimeError):
            with self.runner.session(first.token) as session:
                self.delete_in_session(session)
                raise RuntimeError('abort user operation')
        self.assertEqual(self.values('companies'), [(1, 'initial')])
        with self.assertRaises(MigrationError):
            with self.runner.session(replace(first.token, revision='wrong')):
                self.fail('stale application was allowed')

    def test_failed_creation_rolls_back_tables_seeds_and_marker(self):
        first = snapshot()
        self.runner.apply(first, bootstrap=True)
        added = snapshot('v2', (table(), table('user', 'users')))
        with self.assertRaises(RuntimeError):
            self.apply_with_failure(added, first.token)
        self.assertFalse(self.has_table('users'))
        self.runner.check(first.token)
        self.runner.apply(added, expected=first.token)
        self.assertEqual(self.values('users'), [(1, 'initial')])

    def test_failed_bootstrap_leaves_no_objects_or_success_marker(self):
        with self.assertRaises(RuntimeError):
            self.apply_with_failure(snapshot(), None, bootstrap=True)
        self.assertFalse(self.has_table('_garns_state'))
        self.assertFalse(self.has_table('companies'))
        self.runner.apply(snapshot(), bootstrap=True)

    def test_corrupted_hash_never_counts_as_ready(self):
        self.runner.apply(snapshot(), bootstrap=True)
        self.corrupt_hash()
        with self.assertRaises(MigrationError):
            self.runner.check(snapshot().token)

    def test_conflicting_new_name_is_not_adopted(self):
        self.create_unrelated('companies')
        with self.assertRaises(MigrationError):
            self.runner.apply(snapshot(), bootstrap=True)
        self.assertFalse(self.has_table('_garns_state'))
