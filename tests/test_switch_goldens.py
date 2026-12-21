"""Pin current production sources, outcomes and Python import observations."""
import hashlib
import json
from pathlib import Path
import re
import unittest

from garns.resolved_graph import from_graph_json, resolve_sources
from garns._snapshot import snapshots
from garns.native_parser import parse_document

HERE = Path(__file__).resolve().parent
RUST = HERE.parent / 'native/resolver/tests'
DATA = RUST / 'data'


def programs():
    # Inline fixtures stay in their original Rust test, with no copied corpus.
    inline = (RUST / 'scheduler_variadics.rs').read_text()
    bodies = {}
    for call in inline.split('graph_golden::check(')[1:]:
        literal = call.lstrip().splitlines()[0].rstrip(',')
        if literal.startswith('"'):
            name = re.search(r'"(templates/[^"]+\.resolved\.garns\.json)"', call)[1]
            bodies[name] = json.loads(literal)
    for fixture in sorted(DATA.rglob('*.resolved.garns.json')):
        name = fixture.relative_to(DATA).as_posix()
        path = DATA / name.replace('.resolved.garns.json', '.garns')
        source = path.read_text() if path.exists() else bodies[name]
        yield name, source, fixture.read_text()


def pins():
    def digest(s):
        return hashlib.sha256(s.encode()).hexdigest()
    return ''.join(f'{name}\t{digest(source)}\t{digest(text)}\n'
                   for name, source, text in programs())


def with_offsets(text, source):
    """Derive the one additive application delta from pinned source coordinates."""
    document = json.loads(text)
    lines = source.splitlines(keepends=True)
    for node in document["nodes"].values():
        at = node.get("origin")
        if at and at["line"] > 1:
            at["start"] = sum(map(len, lines[:at["line"] - 1])) + at["column"] - 1
    return json.dumps(document, ensure_ascii=False, sort_keys=True, indent=2) + "\n"


FORWARDED = "templates/inline_written_module_families_auto_apply_but_captured_families_do_not.resolved.garns.json"
NOTES = [("Test", 229), ("D", 330), ("X", 93), ("M", 1), ("Xs", 184), ("forwarded argument", 219)]


def with_provenance(text):
    doc = json.loads(text)
    diagnostic, = doc["diagnostics"]
    diagnostic["id"] = "d-bdc5356ac066caae"
    diagnostic["message"] = ("argument has incompatible kind: captured family M stays unapplied; "
                             "use an explicit empty application M[] (F[]) before capturing the family")
    diagnostic["origin"]["column"] = 348
    diagnostic["related"] = [dict(message=title, origin=dict(diagnostic["origin"], column=column))
                             for title, column in NOTES]
    doc["roots"][3]["diagnostics"] = [diagnostic["id"]]
    return json.dumps(doc, ensure_ascii=False, sort_keys=True, indent=2) + "\n"


class GoldenProduct(unittest.TestCase):
    def test_programs_outcomes_and_graph_views(self):
        self.assertEqual(pins(), (HERE / 'switch-goldens.tsv').read_text())
        self.assertEqual(len(list(programs())), 22)
        for name, source, text in programs():
            with self.subTest(name=name):
                expected = json.loads(text)
                roots = expected['roots']
                file = 'main.garns'
                if roots[0]['role'] == 'world':
                    doc = parse_document(source, file)
                    live = snapshots({file: doc}).checked_graph(file)
                else:
                    requests = [(file, r['selector']) for r in roots]
                    live = resolve_sources({file: source}, requests, max_depth=4096)
                for graph in (live, from_graph_json(text)):
                    current = (with_offsets(text, source)
                               if graph is live and name == "resolved_graph/application.resolved.garns.json"
                               else text)
                    if graph is live and name == FORWARDED:
                        current = with_provenance(text)
                    self.assertEqual(graph.to_json(), current)
                    self.assertEqual(from_graph_json(current).to_json(), current)
                    self.assertEqual(graph.state, expected['state'])
                    self.assertEqual(len(graph.roots()), len(roots))
                    for root, record in zip(graph.roots(), roots):
                        self.assertEqual(root.state, record['state'])
                        self.assertEqual(root.role, record['role'])
                        self.assertEqual(root.selector, tuple(record['selector']))
                        self.assertEqual(len(root.diagnostics), len(record['diagnostics']))
                        if record['node'] is None:
                            self.assertIsNone(root.declaration)
                        else:
                            node = expected['nodes'][record['node']['ref']]
                            self.assertEqual(root.declaration.name, node['name'])
                    if name == 'templates/peeling.resolved.garns.json':
                        a, b = (root.declaration for root in graph.roots())
                        self.assertNotEqual(a.identity, b.identity)
                        self.assertEqual(a.alias_target.identity, b.alias_target.identity)

    def test_forwarded_store_across_lines(self):
        path = (RUST.parents[1] / "conformance/cases/captured/template_sources"
                / "expansion_elements_do_not_receive_scalar_auto_application__0.json")
        capture = path.read_bytes()
        self.assertEqual(hashlib.sha256(capture).hexdigest(),
                         "df92040e4a4be135b36b89474cc4abb52293e5da04b6f10d44469bc43e2c01ee")
        document, = json.loads(capture)["documents"]
        file, source = document["path"], document["text"]
        sites = [(4, 122), (4, 1), (4, 102), (2, 13), (1, 1), (3, 16), (3, 51)]
        batch = snapshots({file: parse_document(source, file)})
        error, = batch.check()["diagnostics"]
        self.assertEqual(error["code"], "E_ARGUMENT_KIND")
        self.assertEqual([(d["line"], d["column"]) for d in [error, *error["related"]]], sites)
        for order in (("Direct", "Good", "Bad"), ("Bad", "Good", "Direct"), ("Bad",)):
            live = resolve_sources({file: source}, [(file, ("Test", name)) for name in order])
            for graph in live, from_graph_json(live.to_json()):
                error, = graph.diagnostics
                self.assertEqual(error["code"], "E_ARGUMENT_KIND")
                self.assertIn("Store[]", error["message"])
                self.assertEqual(graph.roots()[order.index("Bad")].diagnostics, (error,))
                origins = [d["origin"] for d in [error, *error["related"]]]
                self.assertEqual([(o["file"], o["line"], o["column"]) for o in origins],
                                 [(file, line, column) for line, column in sites])
                if len(order) > 1:
                    first, second = [r.declaration.alias_target for r in graph.roots()
                                     if r.state == "complete"]
                    self.assertEqual(first.identity, second.identity)

    def test_forwarding_diagnostic_orders(self):
        _, source, text = next(x for x in programs() if x[0] == FORWARDED)
        for order in ("ABCDEF", "FEDCBA", "D"):
            with self.subTest(order=order):
                live = resolve_sources({"main.garns": source},
                                       [("main.garns", ("Test", name)) for name in order],
                                       max_depth=4096)
                for graph in (live, from_graph_json(live.to_json())):
                    roots = graph.roots()
                    error, = graph.diagnostics
                    self.assertEqual(roots[order.index("D")].diagnostics, (error,))
                    self.assertEqual(error["code"], "E_ARGUMENT_KIND")
                    self.assertIn("M[]", error["message"])
                    sites = [error["origin"]] + [note["origin"] for note in error["related"]]
                    self.assertEqual([(o["file"], o["line"], o["column"]) for o in sites],
                                     [("main.garns", 1, col) for col in (348, 229, 330, 93, 1, 184, 219)])
                    self.assertEqual([(n["message"], n["origin"]["column"]) for n in error["related"]], NOTES)
                    if order != "D":
                        ids = {root.selector[-1]: root.declaration.alias_target.identity
                               for root in roots if root.state == "complete"}
                        self.assertEqual(set(ids), set("ABCEF"))
                        self.assertEqual(len({ids[n] for n in "ABEF"}), 1)
                        self.assertNotEqual(ids["A"], ids["C"])
                        expected = json.loads(with_provenance(text))
                        if order == "FEDCBA":
                            expected["roots"].reverse()
                        self.assertEqual(json.loads(graph.to_json()), expected)

    def test_depth_five_graph(self):
        source = ("module Test { public alias A = B; public alias B = C; public alias C = D; "
                  "public alias D = E; public alias E = F; public alias F = G; "
                  "public alias G = Integer; public alias Good = Integer }")
        live = resolve_sources({"test": source}, [("test", ("Test", n)) for n in ("A", "Good")],
                               max_depth=5)
        for graph in (live, from_graph_json(live.to_json())):
            bad, good = graph.roots()
            self.assertEqual((bad.state, good.state), ("failed", "complete"))
            self.assertEqual(good.declaration.alias_target.name, "Integer")
            error, = bad.diagnostics
            self.assertEqual((error["code"], error["origin"]["line"], error["origin"]["column"]),
                             ("E_ALIAS_LIMIT", 1, 132))
            self.assertEqual(error["related"], ())

    def test_projected_pack_origins(self):
        source = ("module M[...Xs] {} module Take[module First,module Second] {} "
                  "module F[...Xs]{public alias R=Take[Xs...]} "
                  "alias A[...Ys]=F[M[],Ys...] module Test {public alias Bad=A[M].R}")
        graph = resolve_sources({"main.garns": source}, [("main.garns", ("Test", "Bad"))],
                                max_depth=4096)
        for view in (graph, from_graph_json(graph.to_json())):
            error, = view.diagnostics
            self.assertEqual((error["code"], error["origin"]["column"]),
                             ("E_ARGUMENT_KIND", source.index("M].R") + 1))
            self.assertEqual([(n["message"], n["origin"]["column"]) for n in error["related"]],
                             [("Test", 135), ("Bad", 155), ("Second", 45), ("M", 1),
                              ("Ys", 115), ("forwarded argument", 123), ("Xs", 72),
                              ("forwarded argument", 98)])

    def test_inherited_forwarding_is_per_caller(self):
        for body, path in [("Take[Xs...]", "R"), ("F[Xs...]", "R.R")]:
            source = ("module M[...Xs] {} module Take[module X] {} "
                      "module F[...Xs]{public alias R=Take[Xs...]} "
                      f"module Base[...Xs]{{public alias R={body}}} "
                      "module H[...Ys] inherits Base[Ys...] {} "
                      f"module Test {{ public alias A=H[M].{path} public alias B=H[M].{path} }}")
            positions = [m.start() + 1 for m in re.finditer(r"M\]", source)]
            for order in ("AB", "BA"):
                with self.subTest(order=order, path=path):
                    live = resolve_sources({"a": source}, [("a", ("Test", name)) for name in order])
                    for graph in (live, from_graph_json(live.to_json())):
                        self.assertEqual(len(graph.diagnostics), 2)
                        for name, root in zip(order, graph.roots()):
                            error, = root.diagnostics
                            self.assertEqual(error["code"], "E_ARGUMENT_KIND")
                            self.assertEqual(error["origin"]["column"], positions["AB".index(name)])
                            notes = error["related"]
                            self.assertEqual([n["message"] for n in notes[:6]],
                                             ["Test", name, "X", "M", "Ys", "forwarded argument"])
                            self.assertEqual(notes[5]["origin"]["column"], source.index("[Ys...") + 1)
                            self.assertEqual(notes[-1]["origin"]["column"], source.index(
                                "[Xs...]", source.index("module Base" if path == "R" else "module F")) + 1)
            report = snapshots({"a": parse_document(source, "a")}).check()
            self.assertEqual(sorted(d["column"] for d in report["diagnostics"]
                                    if d["code"] == "E_ARGUMENT_KIND"), positions)

    def test_required_family_arguments(self):
        source = ("module M[type T] {} module Take[module X] {} "
                  "module F[...Xs]{public alias R=Take[Xs...]} "
                  "module Test {public alias Bad=F[M].R public alias Good=F[M[Text]].R}")
        graph = resolve_sources({"a": source}, [("a", ("Test", n)) for n in ("Bad", "Good")])
        self.assertEqual([r.state for r in graph.roots()], ["failed", "complete"])
        error, = graph.diagnostics
        self.assertEqual(error["origin"]["column"], source.index("M].R") + 1)
        self.assertIn("required arguments", error["message"])
        self.assertNotIn("M[]", error["message"])

    def test_nested_receivers_keep_each_capture(self):
        prefix = "module M[...As] {} module Take[module X] {} module F[...Xs]{public alias R=Take[Xs...]} "
        for modules, use, packs in [
            ("module Box[module Z]{public alias Q=Z} module Base[...Ys]{public alias R=Box[F[Ys...]]} "
             "module A[...Ts] inherits Base[Ts...] {}", "A[M].R.Q.R", ["Ts", "Ys", "Xs"]),
            ("module Base[...Zs] {public module I {public alias R=Take[Zs...]}} "
             "module H[...Ys] inherits Base[Ys...] {}", "H[M].I.R", ["Ys", "Zs"]),
            ("module H[module Y] {public alias R=Y.R}", "H[F[M]].R", ["Xs"]),
            ("module Base[module Z]{public alias Q=Z} module H[module Y] inherits Base[Y] {}",
             "H[F[M]].Q.R", ["Xs"]),
            ("module Base[module Z]{public alias Q=Z} module H[module Y] inherits Base[Y] {public alias R=Q.R}",
             "H[F[M]].R", ["Xs"]),
            ("module Base[module Z]{public alias Q=Z} module H[...Ys] inherits Base[F[Ys...]] {}",
             "H[M].Q.R", ["Ys", "Xs"]),
            ("module Base[module Y] {public alias R=Y} module H[...Ys] inherits Base[F[Ys...]] {}",
             "H[M].R.R", ["Ys", "Xs"]),
            ("module Base[...Ys]{public alias Q=F[Ys...]} module H[module Y] {public alias R=Y.Q.R}",
             "H[Base[M]].R", ["Ys", "Xs"]),
            ("module Base[...Ys]{public alias Q=F[Ys...]} module H[module Y] {public alias R=Y.Q}",
             "H[Base[M]].R.R", ["Ys", "Xs"]),
        ]:
            source = prefix + modules + f" module Test {{public alias D={use} public alias E={use}}}"
            sites = {name: source.index("M]", source.index("alias " + name + "=")) + 1 for name in "DE"}
            for order in ("DE", "ED"):
                with self.subTest(use=use, order=order):
                    live = resolve_sources({"a": source}, [("a", ("Test", n)) for n in order])
                    for graph in (live, from_graph_json(live.to_json())):
                        self.assertEqual(len(graph.diagnostics), 2)
                        for name, root in zip(order, graph.roots()):
                            error, = root.diagnostics
                            self.assertEqual(error["code"], "E_ARGUMENT_KIND")
                            self.assertEqual(error["origin"]["column"], sites[name])
                            self.assertEqual([n["message"] for n in error["related"]],
                                             ["Test", name, "X", "M"] +
                                             [v for pack in packs for v in (pack, "forwarded argument")])
            errors = snapshots({"a": parse_document(source, "a")}).check()["diagnostics"]
            self.assertEqual(sorted(e["column"] for e in errors if e["code"] == "E_ARGUMENT_KIND"),
                             sorted(sites.values()))

    def test_inherited_lexical_module_keeps_enclosing_actual(self):
        cases = [
            ("As", "module Base[module Z]{public module I {public alias Q=Z}}", "H[M].I.Q.R",
             "module Test {public alias D=%s public alias E=%s}", "DE", [220, 246], [225, 257]),
            ("Xs", "module Base[module Y] {public module I {public alias R=Y.R}}", "H[M].I.R",
             "module Test { public alias A=%s public alias B=%s }", "AB", [224, 248], [229, 259]),
            ("As", "module Base[module Z]{public module I inherits Z {}}", "H[M].I.R",
             "module Test {public alias D=%s public alias E=%s}", "DE", [215, 239], [220, 250]),
            ("Xs", "module Base[module Y] {public module I inherits Y {}}", "H[M].I.R",
             "module Test { public alias A=%s public alias B=%s }", "AB", [217, 241], [222, 252]),
        ]
        for pack, base, use, wrapper, names, sites, direct_sites in cases:
            prefix = (f"module M[...{pack}] {{}} module Take[module X] {{}} "
                      "module F[...Xs]{public alias R=Take[Xs...]} "
                      f"{base} module H[...Ys] inherits Base[F[Ys...]] {{}} ")
            self.check_lexical_views(prefix, use, wrapper, names, sites, direct_sites)

    def test_bound_module_actual_keeps_enclosing_inputs(self):
        prefix = ("module M[...As] {} module Take[module X] {} "
                  "module F[...Xs]{public module K {public alias R=Take[Xs...]}} "
                  "module Base[module Z]{public module I inherits Z {}} "
                  "module H[...Ys] inherits Base[F[Ys...].K] {} ")
        self.check_lexical_views(prefix, "H[M].I.R", "module Test {public alias D=%s public alias E=%s}",
                                 "DE", [235, 259], [240, 272], "Base[F[M].K]")
        prefix = ("module M[...Xs] {} module Take[module X] {} module F[...Xs]{public alias R=Take[Xs...]} "
                  "module Base[module Y] {public module I inherits Y {}} "
                  "module H[...Ys] inherits Base[F[Ys...]] {} module Via[module W] inherits W {} ")
        self.check_lexical_views(prefix, "Via[H[M].I].R", "module Test { public alias A=%s public alias B=%s }",
                                 "AB", [256, 285], [261, 296])

    def check_lexical_views(self, prefix, use, wrapper, names, sites, direct_sites, actual="Base[F[M]]"):
        for direct in (False, True):
            expr = use.replace("H[M]", actual) if direct else use
            source = prefix + wrapper % (expr, expr)
            columns = [m.start() + 1 for m in re.finditer(r"M\]", source)]
            self.assertEqual(columns, direct_sites if direct else sites)
            expected = {}
            for name, column in zip(names, columns):
                notes = [("Test", source.index("module Test") + 1),
                         (name, source.index("alias " + name + "=") + 1), ("X", 32), ("M", 1)]
                if not direct:
                    notes += [("Ys", source.index("...Ys") + 1),
                              ("forwarded argument", source.index("[Ys...") + 1)]
                notes += [("Xs", source.index("...Xs", source.index("module F")) + 1),
                          ("forwarded argument", source.index("[Xs...") + 1)]
                expected[name] = ("E_ARGUMENT_KIND", column, notes)
            with self.subTest(use=expr):
                for order in (names, names[::-1]):
                    live = resolve_sources({"a": source}, [("a", ("Test", n)) for n in order])
                    for graph in (live, from_graph_json(live.to_json())):
                        self.assertEqual(len(graph.diagnostics), 2)
                        for name, root in zip(order, graph.roots(), strict=True):
                            error, = root.diagnostics
                            notes = [(n["message"], n["origin"]["column"]) for n in error["related"]]
                            self.assertEqual((error["code"], error["origin"]["column"], notes),
                                             expected[name])
                report = snapshots({"a": parse_document(source, "a")}).check()
                self.assertCountEqual([(d["code"], d["column"],
                                        [(n["declaration"], n["column"]) for n in d["related"]])
                                       for d in report["diagnostics"]], expected.values())
