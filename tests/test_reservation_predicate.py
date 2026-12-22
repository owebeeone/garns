"""An existential predicate binds one row at a time, without a unique-link assumption."""
import unittest
from pathlib import Path

from garns import parse_document
from garns._snapshot import snapshots


class ReservationPredicate(unittest.TestCase):
    def test_binding(self):
        prefix = """world W {
            record A {id:Integer}
            resource Items of A {identity(id) supplied}
            record B {id:Integer identity owner:optional identity[Items]}
            resource Links of B {identity(id) supplied}
            predicate Has(item:identity[Items]) = """
        for expr, expected in (
            ("exists Links r where r.owner == item", []),
            ("exists Links r where r.id == item", ["E_TYPE"]),
            ("exists Links r where r.bad == item", ["E_MEMBER"]),
            ("exists Links item where true", ["E_DUPLICATE"]),
            ("exists Links r where r.id", ["E_TYPE"]),
        ):
            source = prefix + expr + "} create W as w build mainBuild {world w}"
            for reverse in (False, True):
                session = snapshots({"a": parse_document(source, "a")})
                check, analyze = session.check, lambda: session.analyze("a")
                for run in ((analyze, check, analyze) if reverse else (check, analyze, check)):
                    report = run()
                    self.assertEqual([d["code"] for d in report["diagnostics"]], expected, expr)

    def test_translation_and_reference_semantics(self):
        # Reference truth table only. The compiler does not execute database queries.
        root = Path(__file__).resolve().parents[1]
        model = (root / "examples/public-applications/t2/persistence.garns").read_text()
        self.assertIn("exists Reservations r where r.item == item", model)
        for owners, expected in (([], False), ([None, 2], False), ([1], True), ([1, 1], True)):
            self.assertEqual(any(owner == 1 for owner in owners), expected)
