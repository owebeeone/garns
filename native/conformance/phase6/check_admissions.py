"""Run from the member root with a freshly installed wheel and python -I -B."""
import sys
import unittest
from pathlib import Path


class Block:
    def find_spec(self, fullname, path=None, target=None):
        if fullname.split(".")[0] == "lark" or fullname.startswith(
            ("garns.frontend", "garns.values", "garns.resolved_graph.adapter")
        ):
            raise AssertionError(fullname)


def site(origin):
    return origin["file"], origin["line"], origin["column"]


def diagnostic(error):
    return (error["code"], site(error.get("origin", error)),
            tuple(site(n.get("origin", n)) for n in error["related"]))


class Admissions(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.cases = projected()
        cls.index = list(rows(HERE / "reviews.tsv"))

    def test_public(self):
        count = 0
        targets = actuals()
        for i in sorted({i for i, alias in targets}):
            case = self.cases[self.index[i - 2]["path"]]
            doc, = case["documents"]
            file, source = doc["path"], doc["text"]
            expected = {step["query"]["alias"]: diagnostic(step["expected"]["result"]["error"])
                        for step in case["script"] if (i, step["query"]["alias"]) in targets}
            count += len(expected)
            with self.subTest(line=i):
                library = snapshots({file: parse_document(source, file)}).check()["diagnostics"]
                relevant = {(code, origin) for code, origin, _ in expected.values()}
                self.assertCountEqual([diagnostic(e) for e in library if (e["code"], site(e)) in relevant],
                                      set(expected.values()))
                orders = [(alias,) for alias in expected]
                if len(expected) > 1:
                    orders.extend([tuple(expected), tuple(reversed(expected))])
                for order in orders:
                    live = resolve_sources({file: source}, [(file, ("Test", a)) for a in order])
                    for graph in live, from_graph_json(live.to_json()):
                        self.assertCountEqual([diagnostic(e) for e in graph.diagnostics],
                                              {expected[a] for a in order})
                        for root, alias in zip(graph.roots(), order, strict=True):
                            self.assertEqual([diagnostic(e) for e in root.diagnostics], [expected[alias]])
        self.assertEqual(count, 44)

    def test_nested_equal_values(self):
        source = """module Need[value N:Integer] {}
module Mid[...Ys] {public alias R=Need[Ys...]}
module Outer[...Xs] {public alias R=Mid[Xs...].R}
module Test {alias A=Outer[true].R
alias B=Outer[true].R}"""
        file = "/p/main.garns"
        for order in ("AB", "BA"):
            live = resolve_sources({file: source}, [(file, ("Test", a)) for a in order])
            for graph in live, from_graph_json(live.to_json()):
                self.assertEqual(len(graph.diagnostics), 2)
                for root, alias in zip(graph.roots(), order, strict=True):
                    error, = root.diagnostics
                    line = 4 if alias == "A" else 5
                    self.assertEqual(error["code"], "E_CONSTANT_OPERAND_TYPE")
                    column = source.splitlines()[line - 1].index("true") + 1
                    self.assertEqual(site(error["origin"]), (file, line, column))
                    self.assertEqual([site(n["origin"])[1] for n in error["related"]], [4, line, 1, 3, 3, 2, 2])


if __name__ == "__main__":
    sys.meta_path.insert(0, Block())
    from garns.native_parser import parse_document
    from garns._snapshot import snapshots
    from garns.resolved_graph import from_graph_json, resolve_sources
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    from admissions import HERE, actuals, projected, rows
    unittest.main()
