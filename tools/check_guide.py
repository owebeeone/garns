"""Run the reader exercises in temporary copies. Add --native for graph examples."""
import json
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
EXAMPLES = ROOT / "examples/guide"
GUIDE = ROOT / "docs/guide"


class Pages(unittest.TestCase):
    def test_pages(self):
        chapters = sorted(GUIDE.glob("[0-9][0-9]-*.md"))
        self.assertEqual(len(chapters), 10)
        index = (GUIDE / "README.md").read_text(encoding="utf-8")
        sources = [file.read_text(encoding="utf-8") for file in EXAMPLES.rglob("*.garns")]
        for page in [ROOT / "README.md", *GUIDE.glob("*.md")]:
            text = page.read_text(encoding="utf-8")
            if page in chapters:
                self.assertIn(f"]({page.name})", index)
            for target in re.findall(r"\]\(([^)]+)\)", text):
                if "://" not in target:
                    self.assertTrue((page.parent / target.split("#")[0]).exists(), (page, target))
            if page.parent == GUIDE:
                for block in re.findall(r"```garns\n(.*?)\n```", text, re.S):
                    self.assertTrue(any(block in source for source in sources), (page, block))

    def test_automation(self):
        text = (GUIDE / "10-automation.md").read_text(encoding="utf-8")
        check, graph = re.findall(r"```python\n(.*?)\n```", text, re.S)
        cases = [(check, "True True")]
        if NATIVE:
            cases.append((graph, "4"))
            worlds = (GUIDE / "08-worlds.md").read_text(encoding="utf-8")
            application, = re.findall(r"```python\n(.*?)\n```", worlds, re.S)
            cases.append((application, "complete ['Library']"))
        for script, expected in cases:
            result = subprocess.run([sys.executable, "-c", script], cwd=ROOT, text=True,
                                    capture_output=True, timeout=70)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(result.stdout.strip(), expected)


class ExampleFiles(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.directory = Path(temporary.name)
        shutil.copytree(EXAMPLES, self.directory, dirs_exist_ok=True)

    def edit(self, path, old, new):
        source = self.directory / path
        text = source.read_text(encoding="utf-8")
        self.assertEqual(text.count(old), 1, old)
        source.write_text(text.replace(old, new), encoding="utf-8")


class Exercises(ExampleFiles):
    def cli(self, path, command="check", status=0, expected=None):
        args = [sys.executable, "-m", "garns", command, str(self.directory / path),
                "--diagnostic-format", "jsonl"]
        if command != "parse":
            args.append("--json")
        if command == "check":
            args.append("--require-complete")
        result = subprocess.run(args, capture_output=True, cwd=ROOT, text=True, timeout=60)
        self.assertEqual(result.returncode, status, (path, result.stderr[:1200]))
        issues = [json.loads(line) for line in result.stderr.splitlines()]
        if expected:
            self.assertTrue(issues, path)
            issue = issues[0]
            self.assertEqual(issue["schema"], "garns.diagnostic.v1")
            location = issue["location"] or {}
            self.assertEqual((issue["code"], location.get("line"), location.get("column")), expected)
        else:
            self.assertEqual(issues, [])
        if command == "parse" or not result.stdout:
            self.assertTrue(command == "parse" or status == 2)
            return
        report = json.loads(result.stdout)
        self.assertEqual(report["schema"], "garns.frontend.v2")
        if status == 0:
            self.assertTrue(report["passed"] and report["complete"])
            self.assertFalse(report["dependent_obligations"])
        return report

    def test_chapters(self):
        for path in ("first", "clients", "startup", "fleet/main", "wifi",
                     "database/books", "database/copies", "database/main"):
            with self.subTest(path=path):
                report = self.cli(path + ".garns")
                self.assertEqual(report["files"], 2 if path == "fleet/main" else 1)
        self.cli("database/options.garns", "parse")
        self.edit("database/books.garns", "title: Text", "title: Text\n        subtitle: optional Text")
        self.cli("database/books.garns")
        self.edit("fleet/main.garns", "Worker[4]", "Roles.Worker[4]")
        self.cli("fleet/main.garns")

    def test_mistakes(self):
        cases = [
            ("first", "= Retries", "= Retris", "E_NAME", 2, 31),
            ("first", "Client[3]", "Client[3, 4]", "E_ARITY", 4, 14),
            ("clients", "Client[3]", 'Client["3"]', "E_CONSTANT_OPERAND_TYPE", 6, 15),
            ("startup", "250", '"fast"', "E_CONSTANT_OPERAND_TYPE", 8, 18),
            ("fleet/main", "Blue, Green", "Blue, Geen", "E_NAME", 8, 23),
            ("fleet/main", "roles.garns", "missing.garns", "E_IMPORT_LOAD", 1, 1),
            ("database/books", "title: Text", "title: Txe", "E_NAME", 4, 16),
            ("database/copies", "identity[Books]", "identity[Missing]", "E_NAME", 13, 24),
        ]
        for name, old, new, code, line, column in cases:
            with self.subTest(edit=new):
                path = name + ".garns"
                self.edit(path, old, new)
                if new == "= Retris":
                    self.cli(path, "parse")
                self.cli(path, status=2 if code == "E_IMPORT_LOAD" else 1,
                         expected=(code, line, column))
                self.edit(path, new, old)

    def test_troubleshooting(self):
        self.cli("missing.garns", status=2, expected=("E_INPUT", None, None))
        name = "example.garns"
        source = self.directory / name
        source.write_text("module Show[component Input] { public alias Label = Input.Name }\n")
        report = self.cli(name, status=3, expected=("E_INCOMPLETE", 1, 53))
        self.assertFalse(report["complete"])
        self.assertTrue(report["dependent_obligations"])
        source.write_text('module Show { public alias Label = "Lobby" }\n')
        self.cli(name)
        source.write_text("module A { type X = X }\n")
        self.cli(name, status=1, expected=("E_ALIAS_CYCLE", 1, 21))
        self.edit(name, "X = X", "X = Integer")
        self.cli(name)
        source.write_text("module A { public type Id = Integer }\n"
                          "module B { public type Id = Text }\n"
                          "module C inherits A, B { public type Key = Id }\n")
        self.cli(name, status=1, expected=("E_AMBIGUOUS", 3, 22))
        for choice in ("A.Id", "B.Id"):
            self.edit(name, "Key = Id", f"Key = {choice}")
            self.cli(name)
            self.edit(name, f"Key = {choice}", "Key = Id")

    def test_keyless_tags(self):
        path = "database/tags.garns"
        report = self.cli(path, "analyze")
        self.assertTrue(report["coverage_complete"])
        self.assertEqual(len(report["analysis_targets"]), 1)
        self.edit(path, "keyless resource Tags", "resource Tags")
        self.cli(path, "analyze", 1, ("E_TYPE", 6, 26))

    def test_ownership(self):
        path = "database/main.garns"
        for shared in (True, False):
            if not shared:
                self.edit(path, "public create Desk[SharedBooks] as South",
                          "public create Catalogue as OtherBooks\n"
                          "    public create Desk[OtherBooks] as South")
            report = self.cli(path, "analyze")
            self.assertTrue(report["coverage_complete"])
            targets = report["analysis_targets"]
            self.assertEqual({t["name"] for t in targets}, {"mainBuild", "mainDeployment"})
            first, second = [t["worlds"][0]["instance"] for t in targets]
            self.assertTrue(first)
            self.assertEqual(first, second)
            north, south = [b["selection"]["instance"] for a in report["template_applications"]
                            for b in a["bindings"] if b["name"] == "Stock"]
            self.assertTrue(north and south)
            self.assertEqual(north == south, shared)

    def test_analysis(self):
        path = "database/main.garns"
        self.edit(path, "Stock] {}", "Stock] { public shared inherit Stock }")
        self.cli(path, "analyze")
        shutil.copyfile(EXAMPLES / path, self.directory / path)
        self.edit(path, "public query allBooks() { select { Books } }", "")
        self.cli(path)
        self.cli(path, "analyze", 1, ("E_REFERENCE_RELATION", 3, 12))
        self.cli("database/books.garns", "analyze", 1, ("E_ANALYZE_NO_TARGET", 1, 1))


class NativeSettings(ExampleFiles):
    def read(self, name, values, problems=None):
        result = read_settings(name, self.directory)
        self.assertEqual(result["state"], "failed" if problems else "complete")
        self.assertEqual(result["values"], values)
        self.assertEqual([(d["setting"], d["code"], d["origin"]["line"], d["origin"]["column"])
                          for d in result["issues"]], problems or [])

    def change(self, path, old, new):
        shutil.copyfile(EXAMPLES / path, self.directory / path)
        self.edit(path, old, new)

    def test_startup_and_fleet(self):
        self.read("clients", {"LocalRetries": 0, "LiveRetries": 3})
        app = dict(LocalRetries=0, LocalTimeout=250, LocalLog="debug",
                   LiveRetries=3, LiveTimeout=1500, LiveLog="info")
        self.read("startup", app)
        self.change("startup.garns", "1500", "2000")
        self.read("startup", dict(app, LiveTimeout=2000))
        fleet = dict(FirstHost="web-a.example", FirstPort=8080,
                     SecondHost="web-b.example", SecondPort=8080, WorkerSlots=4)
        self.read("fleet", fleet)
        self.change("fleet/main.garns", "8080", "9090")
        self.read("fleet", dict(fleet, FirstPort=9090, SecondPort=9090))

    def test_shared_network(self):
        original = dict(LobbyName="Library", LobbyRoom="Lobby", StudyName="Library",
                        StudyRoom="Study", CafeName="Library Guest", CafeRoom="Cafe")
        self.read("wifi", original)
        self.change("wifi.garns", '"Library"', '"Campus"')
        campus = dict(original, LobbyName="Campus", StudyName="Campus")
        self.read("wifi", campus)
        self.edit("wifi.garns", '"Study"', '"Upstairs"')
        self.read("wifi", dict(campus, StudyRoom="Upstairs"))
        self.change("wifi.garns", 'Guest, "Cafe"', 'Staff, "Cafe"')
        self.read("wifi", dict(original, CafeName="Library"))

    def test_options(self):
        common = dict(DefaultSchema="public", SinglePrefix="lib_", Reordered="reading",
                      ChoiceCount=2, FirstName="reading")
        values = dict(common, BookSchema="reading", BookPrefix="lib_")
        self.read("options", values)
        path = "database/options.garns"
        self.change(path, "Table[].Namespace", 'Table[Schema["archive"]].Namespace')
        self.read("options", dict(values, DefaultSchema="archive"))
        for invalid in ('Schema["reading"], Schema["other"]', 'Choices["x"]'):
            self.change(path, 'Schema["reading"], Prefix["lib_"]', invalid)
            self.read("options", common, [(key, "E_NO_SPECIALIZATION", 39, 31)
                                          for key in ("BookSchema", "BookPrefix")])
        self.change(path, "pack_element[0", "pack_element[2")
        del values["FirstName"]
        self.read("options", values, [("FirstName", "E_PACK_INDEX", 31, 38)])

    def test_depth(self):
        from garns.resolved_graph import resolve_sources
        documents = {"options.garns": (EXAMPLES / "database/options.garns").read_text()}
        graph = resolve_sources(documents, [("options.garns", ("View", "BookSchema"))], max_depth=1)
        root, = graph.roots()
        self.assertEqual(root.state, "failed")
        self.assertEqual(root.diagnostics[0]["code"], "E_ALIAS_LIMIT")


NATIVE = "--native" in sys.argv


if __name__ == "__main__":
    if NATIVE:
        sys.argv.remove("--native")
        sys.path.insert(0, str(EXAMPLES))
        from read_settings import read_settings
    else:
        NativeSettings = unittest.skip("use --native with the graph extension")(NativeSettings)
    unittest.main(verbosity=2)
