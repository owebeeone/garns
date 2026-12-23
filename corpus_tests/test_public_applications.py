"""Per-application syntax and semantic admission of reviewed public examples."""

from pathlib import Path
import hashlib
import json
import shutil
import subprocess
import sys
import tempfile
import unittest

from garns import parse_document
from garns._reports import validate_report


CORPUS = Path(__file__).resolve().parents[1] / "examples/public-applications"


def assert_read_evidence(case, report):
    """Only a library declaration may rely on a separate concrete instance."""
    case.assertTrue(report["complete"])
    case.assertEqual(report["dependent_obligations"], [])
    concrete = set()
    open_reads = []
    for row in report["read_dependencies"]:
        read = row["read"]
        key = (read["declaration"], read["kind"], read["name"])
        case.assertIsInstance(read["instance"], list)
        if row["fully_instantiated"]:
            if read["instance"]:
                concrete.add(key)
            continue
        case.assertEqual(report["mode"], "library", key)
        case.assertEqual(read["instance"], [], key)
        case.assertEqual(read["bindings"], {}, key)
        case.assertEqual(read["arguments"], [], key)
        open_reads.append(key)
    for key in open_reads:
        case.assertIn(key, concrete, f"No concrete instance for {key}")


class ReadEvidenceTests(unittest.TestCase):
    def test_open_declaration_needs_its_own_concrete_read(self):
        declaration = dict(declaration="M.read", kind="query", name="read",
                           instance=[], bindings={}, arguments=[])
        first = dict(read=declaration, fully_instantiated=False)
        bound = dict(read=dict(declaration, instance=["a"]), fully_instantiated=True)
        report = dict(mode="library", complete=True, dependent_obligations=[],
                      read_dependencies=[first, bound])
        assert_read_evidence(self, report)
        for change in (dict(declaration="N.read"), dict(kind="question"),
                       dict(name="other"), dict(instance=[])):
            other = dict(bound, read=dict(bound["read"], **change))
            with self.subTest(change=change), self.assertRaises(AssertionError):
                assert_read_evidence(self, dict(report, read_dependencies=[first, other]))
        for change in (dict(mode="analysis"), dict(dependent_obligations=[{}]),
                       dict(complete=False), dict(read_dependencies=[first])):
            with self.subTest(change=change), self.assertRaises(AssertionError):
                assert_read_evidence(self, dict(report, **change))
        for change in (dict(instance=["b"]), dict(arguments=["Text"]),
                       dict(bindings={"T": "Text"})):
            unresolved = dict(first, read=dict(declaration, **change))
            with self.subTest(change=change), self.assertRaises(AssertionError):
                assert_read_evidence(self, dict(report, read_dependencies=[bound, unresolved]))


class PublicApplicationCorpusTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.cache = Path(tempfile.mkdtemp(prefix="garns-public-check-"))
        cls.addClassCleanup(shutil.rmtree, cls.cache)

    def test_assessment_inventory_and_syntax_admission(self):
        manifest = json.loads((CORPUS / "coverage.json").read_text(encoding="utf-8"))
        self.assertEqual(manifest["schema"], "garns.public-applications.v1")
        apps = manifest["applications"]
        self.assertEqual(sum(app["role"] == "candidate" for app in apps), 10)
        self.assertEqual(sum(app["role"] == "supplementary" for app in apps), 3)
        self.assertEqual(len({app["id"] for app in apps}), len(apps))
        indexed = set()
        for app in apps:
            directory = CORPUS / app["id"]
            with self.subTest(application=app["id"]):
                self.assertTrue((directory / "README.md").is_file())
                files = sorted(directory.rglob("*.garns"))
                self.assertTrue(files, "Each assessment must provide its declared schemas")
                self.assertEqual(
                    [path.relative_to(CORPUS).as_posix() for path in files], app["files"]
                )
                self.assertTrue(app["sources"])
                for source in app["sources"]:
                    self.assertRegex(source["revision"], r"^[0-9a-f]{40}$")
                    self.assertTrue(source["url"].startswith("https://github.com/"))
                for path in files:
                    indexed.add(path)
                    source = path.read_text(encoding="utf-8")
                    with self.subTest(file=path.relative_to(CORPUS).as_posix()):
                        self.assertTrue(source.strip())
                        self.assertEqual(
                            hashlib.sha256(path.read_bytes()).hexdigest(),
                            app["artifacts"][path.relative_to(CORPUS).as_posix()],
                            "Update reviewed artifact evidence when changing a schema",
                        )
                        self.assertLessEqual(max(map(len, source.splitlines())), 100)
                        parse_document(source)
        self.assertEqual(indexed, set(CORPUS.rglob("*.garns")))

    def test_each_application_passes_supported_compiler_check(self):
        manifest = json.loads((CORPUS / "coverage.json").read_text(encoding="utf-8"))
        for app in manifest["applications"]:
            with self.subTest(application=app["id"]):
                options = ["--require-complete"] if app["frontend"]["complete"] else []
                result = subprocess.run(
                    [sys.executable, "-m", "garns", "check", str(CORPUS / app["id"]),
                     "--json", "--cache-dir", str(self.cache), *options],
                    cwd=CORPUS.parents[1], capture_output=True, text=True,
                    timeout=app["frontend"].get("timeout_seconds", 120),
                )
                self.assertEqual(result.returncode, 0, result.stderr[:2000] + result.stdout[:1000])
                report = json.loads(result.stdout)
                validate_report(report, "library")
                self.assertEqual(report["diagnostics"], [])
                self.assertTrue(report["passed"])
                assert_read_evidence(self, report)
                for family in app["frontend"].get("selected_specializations", []):
                    self.assertTrue(any(
                        selection["family"]["kind"] == "module" and selection["family"]["name"] == family
                        and selection["selected"]["id"] != selection["family"]["id"]
                        for selection in report["template_applications"]
                    ), f"No concrete specialization selected for {family}")
                canonical = app["frontend"].get("canonical_schema")
                if canonical:
                    strict = subprocess.run(
                        [sys.executable, "-m", "garns", "check",
                         str(CORPUS / canonical["entrypoint"]), "--json", "--cache-dir",
                         str(self.cache), "--require-complete"],
                        cwd=CORPUS.parents[1], capture_output=True, text=True,
                        timeout=app["frontend"].get("timeout_seconds", 120),
                    )
                    self.assertEqual(strict.returncode, 0, strict.stderr[:2000] + strict.stdout[:1000])
                    strict_report = validate_report(json.loads(strict.stdout), "library")
                    assert_read_evidence(self, strict_report)
                    self.assertEqual(strict_report["diagnostics"], [])

    def test_each_application_has_complete_default_analysis_targets(self):
        manifest = json.loads((CORPUS / 'coverage.json').read_text())
        for app in manifest['applications']:
            with self.subTest(application=app['id']):
                entry = CORPUS / app['id'] / 'main.garns'
                self.assertTrue(entry.is_file())
                result = subprocess.run(
                    [sys.executable, '-m', 'garns', 'analyze', str(entry), '--json',
                     '--cache-dir', str(self.cache)], cwd=CORPUS.parents[1],
                    capture_output=True, text=True,
                    timeout=app['frontend'].get('timeout_seconds', 120))
                report = validate_report(json.loads(result.stdout), 'analysis')
                assert_read_evidence(self, report)
                self.assertEqual(report['diagnostics'], [])
                self.assertEqual(report['coverage_status'], 'checked')
                errors = [group for group in report['reference_groups']
                          if group['diagnostic']['severity'] == 'error']
                self.assertEqual(result.returncode, 1 if errors else 0,
                                 result.stderr[:2000] + result.stdout[:1000])
                self.assertEqual(report['coverage_complete'], not errors)
                build, deployment = report['analysis_targets']
                self.assertEqual([build['name'], deployment['name']],
                                 ['mainBuild', 'mainDeployment'])
                self.assertTrue(build['worlds'])
                self.assertEqual([w['reference_id'] for w in build['worlds']],
                                 [w['reference_id'] for w in deployment['worlds']])

    def test_comprehensive_accounting_and_selected_resource_families(self):
        from tools.check_public_inventory import audit

        manifest = json.loads((CORPUS / "coverage.json").read_text(encoding="utf-8"))
        for app in manifest["applications"]:
            with self.subTest(application=app["id"]):
                for relative, expected in app["evidence_artifacts"].items():
                    self.assertEqual(hashlib.sha256((CORPUS / relative).read_bytes()).hexdigest(),
                                     expected)
                result = audit(CORPUS / app["id"], True, self.cache)
                self.assertTrue(result["passed"], result["diagnostics"])
                self.assertTrue(result["discovery_complete"])
                self.assertEqual(result["counts"], app["inventory"]["accounting_counts"])
                self.assertEqual(len(result["selections"]["resources"]),
                                 app["inventory"]["selected_resources"])

    def test_nested_field_provider_captures_enclosing_template_arguments(self):
        from garns.frontend import Resolver
        from garns import parse_document
        from garns.frontend.model import children, first
        from garns.frontend.templates import canonical

        contract = CORPUS / "openedx/field-contracts.garns"
        application = contract.parent / "capture-probe.garns"
        sources = {
            contract: contract.read_text(encoding="utf-8"),
            application: ('import "field-contracts.garns" as fields create fields.DjangoFieldContract[Text, Integer] as words create fields.DjangoFieldContract[Integer, Text] as numbers'),
        }
        documents = {
            path: parse_document(source, str(path))
            for path, source in sources.items()
        }
        resolver = Resolver(documents)
        report = resolver.run()
        self.assertEqual(report["diagnostics"], [])
        self.assertTrue(report["complete"])
        scope = resolver.files[application]
        for name, native, stored in (("words", "Text", "Integer"),
                                     ("numbers", "Integer", "Text")):
            with self.subTest(instance=name):
                selected = resolver.dereference(scope.names[name], scope,
                                                scope.names[name].symbol.node)
                node = selected.symbol.node
                provider = resolver.member(selected, "provider", scope, node)
                hooks = resolver.value_type(provider, scope, node)
                encode = resolver.member(hooks, "get_db_prep_value", scope, node)
                decode = resolver.member(hooks, "from_db_value", scope, node)
                for method, argument_type, result_type in (
                        (encode, native, stored), (decode, stored, native)):
                    parameters = children(first(method.symbol.node, "parameters"), "parameter")
                    value_type = next(child for child in children(parameters[1])
                                      if child["node"] != "name")
                    actual_argument = canonical(resolver,
                                                resolver.declaration_type(method, value_type))
                    actual_result = canonical(resolver,
                                              resolver.value_type(method, scope, node))
                    self.assertEqual(actual_argument.symbol.name, argument_type)
                    self.assertEqual(actual_result.symbol.name, result_type)

    def test_source_audit_specialization_has_actual_members(self):
        from garns.frontend import Resolver, load

        def selected(resolver, path):
            parts = path.split(".")
            scope = next(scope for scope in resolver.files.values() if parts[0] in scope.names)
            node = {"span": {"line": 1, "column": 1}}
            return resolver.dereference(resolver.resolve_path(parts, scope, {}, node), scope, node)

        documents, errors = load([CORPUS / "documenso"])
        self.assertEqual(errors, [])
        resolver = Resolver(documents)
        self.assertTrue(resolver.run()["passed"])
        action = selected(resolver, "PersistedExample.Data.DocumentAuditEvent.action")
        subject = selected(resolver, "PersistedExample.Data.DocumentAuditEvent.subject")
        # Inspect the actual private child in its defining module scope. This is
        # reflection for an oracle, not additional application visibility.
        bundle = selected(resolver, "PersistedExample.Data")
        scope = bundle.symbol.members
        node = {"span": {"line": 1, "column": 1}}
        user = resolver.dereference(resolver.member(bundle, "UserAudit", scope, node), scope, node)
        event = resolver.member(user, "Event", scope, node)
        user_subject = resolver.member(event, "subject", scope, node)
        self.assertEqual(action.symbol.kind, "field")
        node = {"span": {"line": 1, "column": 1}}
        self.assertEqual(resolver.value_type(subject, subject.symbol.scope, node).symbol.name,
                         "optional")
        self.assertNotEqual(resolver.value_type(user_subject, user_subject.symbol.scope, node)
                            .symbol.name, "optional")


if __name__ == "__main__":
    unittest.main()
