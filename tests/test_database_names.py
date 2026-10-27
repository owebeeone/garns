"""Pure safety checks for disposable database names; no connections."""
import unittest
from live_database_support import test_name, owned_name


class TestDatabaseNames(unittest.TestCase):
    def test_distinct_conspicuous_names_and_exact_cleanup_check(self):
        a, b = test_name('bootstrap'), test_name('bootstrap')
        self.assertTrue(a.startswith('garns_test_'))
        self.assertNotEqual(a, b)
        owned_name(a, a)
        for name, expected in [('postgres', 'postgres'), (b, a), ('garns_test_production', 'garns_test_production')]:
            with self.assertRaises(ValueError):
                owned_name(name, expected)
