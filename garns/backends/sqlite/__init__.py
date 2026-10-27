"""SQLite admission includes compilation and per-connection enforcement properties."""
from ..contract import (ATOMIC_MULTI_RECORD, VIRTUAL_COLUMN, FOREIGN_KEY, DEFERRED_FOREIGN_KEY, CapabilityBackend,
                        StartupCheck, configured, native, unsupported)


class SQLiteBackend(CapabilityBackend):
    name = 'sqlite'
    major_families = (3,)
    minimum_precision = 3

    def evaluate(self, profile, requirement):
        if requirement.feature == ATOMIC_MULTI_RECORD:
            return native(requirement, 'transaction within one SQLite database')
        if requirement.feature == VIRTUAL_COLUMN:
            if not profile.version.at_least('3.31.0'):
                return unsupported(requirement, 'generated columns require SQLite 3.31.0')
            return native(requirement, 'virtual column primitive; expression admission remains separate')
        if requirement.feature not in {FOREIGN_KEY, DEFERRED_FOREIGN_KEY}:
            return unsupported(requirement, 'no admission rule for this requirement')
        if not profile.version.at_least('3.6.19'):
            return unsupported(requirement, 'foreign-key enforcement requires SQLite 3.6.19')
        return configured(requirement, profile,
                          (StartupCheck('foreign_keys_compiled', ('yes',)),
                           StartupCheck('foreign_keys', ('on',))),
                          'compiled foreign-key support and enabled connection enforcement')
