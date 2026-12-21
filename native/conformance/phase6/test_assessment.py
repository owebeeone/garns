"""Negative controls for the Switch audit."""
import json
import unittest
from assessment import CASES, HERE, differences, fallback, nominal, replay_log, rows


def case(i):
    path = list(rows(HERE / "reviews.tsv"))[i - 2]["path"]
    return path, json.loads((CASES / path).read_bytes())


class Audit(unittest.TestCase):
    def test_identity(self):
        _, data = case(435)
        nominal(435, data)
        data["script"][2]["expected"]["class"] = 0
        self.assertRaises(ValueError, nominal, 435, data)

    def test_entry(self):
        _, data = case(265)
        fallback(265, data)
        step = next(s for s in data["script"] if s["query"]["alias"] == "Open")
        step["expected"]["result"]["error"]["code"] = "E_TEMPLATE_REQUIREMENT"
        self.assertRaises(ValueError, fallback, 265, data)

    def test_origins(self):
        _, data = case(935)
        result = differences(935, data)
        self.assertIn("6.51->7.79", result)
        self.assertIn("6.51->7.119", result)
        data["documents"][0]["text"] += " Forward[Wrong]"
        self.assertRaises(ValueError, differences, 935, data)
        self.assertIn("2.37->2.37", differences(909, case(909)[1]))

    def test_restricted(self):
        path, _ = case(503)
        report = [(503, path)]
        line = path + " positions=2 orders=OracleOrderDependent { agreeing: Passes(49) } failed=0"
        replay_log(report, [line])
        for altered in ([], [line, line], [line.replace("49", "3")], [line[:-1] + "1"]):
            self.assertRaises(ValueError, replay_log, report, altered)


if __name__ == "__main__":
    unittest.main()
