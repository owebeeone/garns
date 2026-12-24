"""Repository-only tests for selected instance evidence and audit failure paths."""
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
