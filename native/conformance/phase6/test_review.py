"""Negative controls for the case review. Run with python3 -B test_review.py."""
from contextlib import redirect_stdout
from io import StringIO
import json
from pathlib import Path
import tempfile
import unittest

from review import CASES, HERE, reviewed, rows


class ReviewTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.table = HERE / "reviews.tsv"
        cls.entries = list(rows(cls.table))
        cls.confirmed = next(i for i, row in enumerate(cls.entries) if row["decision"] == "CONFIRM")
        cls.changed = next(i for i, row in enumerate(cls.entries) if "OW-20" in row["reason"])

    def rejected(self, entries):
        columns = list(self.entries[0])
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "changed.tsv"
            path.write_text("\t".join(columns) + "\n" + "".join(
                "\t".join(row[k] for k in columns) + "\n" for row in entries), encoding="utf-8")
            with self.assertRaises(ValueError):
                reviewed(path)

    def test_only_reviewed_status_and_primary_rule_change(self):
        with redirect_stdout(StringIO()):
            cases = reviewed(self.table)
        for row in self.entries:
            name = row["path"]
            if row["decision"] == "GAP":
                self.assertNotIn(name, cases)
            else:
                data = json.loads((CASES / name).read_bytes())
                data.update(status="reviewed", rule=row["rules"].split()[0])
                self.assertEqual(cases[name], data)

    def test_missing_or_duplicate(self):
        self.rejected(self.entries[:-1])
        self.rejected([self.entries[0], *self.entries])

    def test_wrong_digest_unknown_rule_or_missing_evidence(self):
        for change in ({"sha256": "0" * 64}, {"rules": "invented"}, {"reason": " "},
                       {"rules": "-"}, {"decision": "unchecked"}):
            with self.subTest(change=change):
                edited = self.entries.copy()
                edited[self.confirmed] = dict(edited[self.confirmed], **change)
                self.rejected(edited)

    def test_old_expected_outcome_cannot_be_promoted(self):
        edited = self.entries.copy()
        edited[self.changed] = dict(edited[self.changed], decision="CONFIRM", rules="DR-12")
        self.rejected(edited)


if __name__ == "__main__":
    unittest.main()
