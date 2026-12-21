"""Adversarial controls over copies of synthetic cases. No production imports."""
import json
import unittest
from copy import deepcopy
from remaining import CASES, audit, neighbors, predictions, verify


class Remaining(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.cases = predictions()
        cls.ids = {int(n): (path, group) for n, path, group, *_ in audit() if group != "CORRECT"}

    def reject(self, i, edit):
        name, group = self.ids[i]
        case = deepcopy(self.cases[name])
        edit(case)
        with self.assertRaises(ValueError):
            verify(i, group, case)

    def test_every_position(self):
        for i, (name, _) in self.ids.items():
            for j in range(len(self.cases[name]["script"])):
                with self.subTest(i=i, j=j):
                    def change(case):
                        view = case["script"][j]["expected"]
                        view["dependent"] = not view["dependent"]
                    self.reject(i, change)

    def test_world_and_binding(self):
        self.reject(8, lambda d: d["script"][7]["expected"].update({"class": 5}))
        self.reject(8, lambda d: d["script"][4].update(receiver=0))
        self.reject(447, lambda d: d["script"][0]["expected"].update(equivalent_to=[]))
        self.reject(657, lambda d: d["script"][2]["expected"].update(d["script"][4]["expected"]))

    def test_error_and_demand(self):
        self.reject(9, lambda d: d["script"].pop())
        self.reject(11, lambda d: d["script"][-1]["expected"]["result"]["error"].update(column=1))
        self.reject(426, lambda d: d["script"][1]["expected"]["result"]["error"].update(file="entry.garns"))
        self.reject(265, lambda d: d["script"][1]["expected"].update(d["script"][3]["expected"]))
        self.reject(164, lambda d: d["script"][5]["expected"].update(d["script"][8]["expected"]))
        self.reject(182, lambda d: d["script"][2]["expected"].update(d["script"][0]["expected"]))

    def test_depth(self):
        self.reject(503, lambda d: d["session"].update(max_depth=31))
        self.reject(726, lambda d: d["session"].update(max_depth=63))
        controls = neighbors(self.cases)
        for name, control in controls.items():
            case = self.cases[name]
            self.assertEqual(case, json.loads((CASES / name).read_bytes()))
            self.assertEqual(case["session"]["max_depth"] - 1, control["session"]["max_depth"])
            self.assertEqual(case.get("agreeing"), control.get("agreeing"))


if __name__ == "__main__":
    unittest.main()
