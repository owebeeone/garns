"""PostgreSQL 17/18 capability admission, separate from future SQL generation."""
from ..contract import (ATOMIC_MULTI_RECORD, DEFERRED_FOREIGN_KEY, FOREIGN_KEY,
                        CapabilityBackend, VIRTUAL_COLUMN, native, unsupported)


class PostgreSQLBackend(CapabilityBackend):
    name = 'postgresql'
    major_families = (17, 18)

    def evaluate(self, profile, requirement):
        if requirement.feature == VIRTUAL_COLUMN and not profile.version.at_least('18'):
            return unsupported(requirement, 'virtual generated columns require PostgreSQL 18')
        if requirement.feature in {FOREIGN_KEY, DEFERRED_FOREIGN_KEY, ATOMIC_MULTI_RECORD, VIRTUAL_COLUMN}:
            return native(requirement, 'native primitive; expression/mapping admission remains separate')
        return unsupported(requirement, 'no admission rule for this requirement')
