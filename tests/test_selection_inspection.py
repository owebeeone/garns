"""Repository-only tests for selected instance evidence and audit failure paths."""
from itertools import product
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from tools.check_public_inventory import check_selections, identity, inspect_selections


class SelectionInspectionTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name).resolve()
        self.source = self.root / "schema.garns"
        self.prefix = """
            module D {
                public record R { id: Text }
                public resource Rows of R { identity(id) supplied }
            }
            create D as left
            create D as right
        """

    def audit(self, path="left.Rows", file="schema.garns"):
        mapping = {"models": [{"source": "row", "target": {
            "file": file, "resource": "Rows", "selected": {"path": path}}}]}
        return check_selections(self.root, {}, mapping)

    def test_private_alias_swap_keeps_reachable_set_but_changes_selection(self):
        paths = ["left.Rows", "right.Rows", "app.Data.First.Rows"]
        for first, other, expected in [("left", "right", 0), ("right", "left", 1)]:
            self.source.write_text(self.prefix + f"""
                module Both {{
                    private shared inherit {first} as First
                    private shared inherit {other} as Other
                }}
                world App {{ public create Both as Data }}
                create App as app
                world Alternate {{ public create D as Data }}
                create Alternate as alt
            """)
            batch = inspect_selections(self.root, paths)
            self.assertEqual([r["path"] for r in batch["results"]], paths)
            keys = [identity(r["evidence"]["resource"]) for r in batch["results"]]
            self.assertNotEqual(keys[0], keys[1])
            self.assertEqual(keys[2], keys[expected])
            self.assertEqual({identity(r) for r in batch["worlds"]["app"]}, set(keys))
            self.assertTrue(set(keys).isdisjoint(map(identity, batch["worlds"]["alt"])))

    def test_unnamed_share_and_wrong_file(self):
        self.source.write_text(self.prefix + """
            alias left as chosen
            module Bundle { shared inherit left }
            world App { public create Bundle as Data }
            create App as app
        """)
        self.assertEqual(self.audit()["resources"][0]["worlds"], ["app"])
        self.assertEqual(self.audit("chosen.Rows")["resources"][0]["worlds"], ["app"])
        self.assertEqual(self.audit("right.Rows")["diagnostics"][0]["code"],
                         "E_WORLD_REACHABILITY")
        self.assertEqual(self.audit(file="other.garns")["diagnostics"][0]["code"],
                         "E_SELECTED_IDENTITY")

    def test_modifier_and_nested_identity_check_the_selected_owner(self):
        for target in ["left", "right"]:
            self.source.write_text(self.prefix + f"""
                module Links {{
                    public record Link {{
                        id: Text
                        identity owner: optional {target}.Rows {{ deletion cascade }}
                        others: list[identity[{target}.Rows]]
                    }}
                    public resource Rows of Link {{ identity(id) supplied }}
                }}
                module Bundle {{ public shared inherit left as Selected public create Links as LinksData }}
                world App {{ public create Bundle as Data }}
                create App as app
            """)
            result = self.audit("app.Data.LinksData.Rows")
            self.assertEqual(result.get("canonical_identity_references_checked"), 2, result)
            self.assertEqual(result["passed"], target == "left", result)
            self.assertEqual([d["code"] for d in result["diagnostics"]],
                             [] if target == "left" else ["E_REFERENCE_FAMILY"] * 2)

    def test_probe_failure_and_incomplete_evidence_cannot_pass(self):
        report = dict(diagnostics=[], passed=True, complete=True, dependent_obligations=[])
        key = dict(declaration=1, name="Rows", file=str(self.source))
        item = dict(path="left.Rows", evidence=dict(resource=key, references=[]))
        for payload in [OSError("missing probe"), {}, dict(report=report, worlds={}, results=[]),
                        dict(report=report, worlds={"app": [key]}, results=[item]),
                        dict(report=report, worlds={}, results=[dict(item, path="right.Rows")])]:
            with self.subTest(payload=payload), patch(
                    "tools.check_public_inventory.inspect_selections", side_effect=[payload]):
                result = self.audit()
                self.assertFalse(result["passed"])
                self.assertEqual(result["diagnostics"][0]["code"], "E_SELECTION_INPUT")

    def test_build_and_deployment_local_world_define_the_reference_family(self):
        for container, owner in [
            ("build Main {create App as chosen world chosen}", "Main.chosen"),
            ('deployment Main {create App as chosen world chosen '
             'store main=backend("postgresql","18")}', "Main.chosen"),
        ]:
            for qualifier in ("", "optional "):
                for target in ("left", "right"):
                    with self.subTest(container=container, qualifier=qualifier, target=target):
                        self.source.write_text(self.prefix + container + f"""
                            world App {{ public shared inherit left as L }}
                            module Links {{
                                public record Link {{ id: Text identity owner: {qualifier}{target}.Rows }}
                                public resource Rows of Link {{ identity(id) supplied }}
                            }}
                            world Other {{ public create Links as Child }}
                            create Other as other
                        """)
                        result = self.audit("other.Child.Rows")
                        self.assertIn(owner, result.get("worlds", []), result)
                        self.assertEqual(result["canonical_identity_references_checked"], 1)
                        self.assertEqual(result["passed"], target == "left")
                        self.assertEqual([d["code"] for d in result["diagnostics"]],
                                         [] if target == "left" else ["E_REFERENCE_FAMILY"])

    def test_two_qualified_bases_keep_distinct_bound_instances(self):
        from test_named_inheritance import BASE
        self.source.write_text(BASE + """
            module Both inherits Base[Text] as contacts, Base[Integer] as accounts {}
            world App {public create Both as data}
            create App as app
        """)
        paths = ["app.data.contacts.Rows", "app.data.accounts.Rows", "app.data.Rows"]
        batch = inspect_selections(self.root, paths)
        first, second, ambiguous = batch["results"]
        keys = {identity(item["evidence"]["resource"]) for item in (first, second)}
        self.assertEqual(len(keys), 2)
        self.assertEqual(keys, {identity(item) for item in batch["worlds"]["app"]})
        self.assertIsNone(ambiguous["evidence"])

    def test_generic_build_preserves_instance_but_open_obligations_block_audit(self):
        self.source.write_text(self.prefix + """
            world App { public shared inherit left as L }
            build B[type T] {create App as chosen world chosen}
            create B[Text] as product
        """)
        batch = inspect_selections(self.root, ["left.Rows", "product.chosen.L.Rows"])
        left, selected = [identity(item["evidence"]["resource"]) for item in batch["results"]]
        self.assertEqual(left, selected)
        self.assertIn(left, {identity(item) for item in batch["worlds"]["product.chosen"]})
        self.assertTrue(batch["report"]["dependent_obligations"])
        self.assertFalse(self.audit()["passed"])

    def test_exact_resource_alias_preserves_evidence_and_owner(self):
        for owner in ("left", "right"):
            with self.subTest(owner=owner):
                self.source.write_text(self.prefix + f"""
                    alias {owner}.Rows as selected
                    world App {{ public shared inherit left as L }}
                    create App as app
                """)
                paths = ["selected", owner + ".Rows"]
                results = inspect_selections(self.root, paths)["results"]
                self.assertIsNotNone(results[0]["evidence"])
                self.assertEqual(results[0]["evidence"], results[1]["evidence"])
                for path in paths:
                    result = self.audit(path)
                    self.assertEqual(result["passed"], owner == "left", result)
                    self.assertEqual([d["code"] for d in result["diagnostics"]],
                                     [] if owner == "left" else ["E_WORLD_REACHABILITY"])

    def test_resource_body_relationships_check_the_selected_owner(self):
        shapes = [("of Link", "identity(id) supplied"), ("", "identity Text")]
        for (row, key), qualifier, owner in product(shapes, ("", "optional "), ("left", "right")):
            with self.subTest(row=row, owner=owner, qualifier=qualifier):
                self.source.write_text(self.prefix + f"""
                    module Links {{
                        public record Link {{ id: Text }}
                        public resource Rows {row} {{
                            {key}
                            identity owner: {qualifier}{owner}.Rows
                        }}
                    }}
                    world App {{ public shared inherit left as L public create Links as Data }}
                    create App as app
                """)
                result = self.audit("app.Data.Rows")
                self.assertEqual(result.get("canonical_identity_references_checked"), 1, result)
                self.assertEqual(result["passed"], owner == "left", result)
                self.assertEqual([d["code"] for d in result["diagnostics"]],
                                 [] if owner == "left" else ["E_REFERENCE_FAMILY"])
