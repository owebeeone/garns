"""Typed data contexts and component references in authority selectors."""
import unittest

from garns import parse_document
from garns._snapshot import snapshots
from garns.resolved_graph import from_graph_json


class Providers(unittest.TestCase):
    policy = ("world W {requires context policy:Text "
              "requires pure function test(p:Text,x:Text):Boolean "
              "intent X:Text requires test(policy,$)} create W as w build mainBuild {world w}")
    authority = ("module M {public record R {id:Text} public resource Rows of R {identity(id) supplied}} "
                 "world W {public create M as m query q(){select {m.Rows}}} create W as w "
                 "build mainBuild {world w} deployment mainDeployment {world w "
                 'store db=backend("test","1") authority db for w.m.*}')

    def verify(self, source, error=None):
        docs = snapshots({"a": parse_document(source, "a")})
        for report in docs.check(), docs.analyze("a"), docs.check(), docs.analyze("a"):
            if error:
                self.assertIn(error, [d["code"] for d in report["diagnostics"]])
            else:
                self.assertEqual(report["exit_code"], 0, report["diagnostics"])
                self.assertEqual(report["dependent_obligations"], [])
        return docs

    def test_context(self):
        docs = self.verify(self.policy)
        wire = docs.checked_graph("a").to_json()
        self.assertEqual(from_graph_json(wire).to_json(), wire)
        self.verify(self.policy.replace("policy:Text", "policy:Integer"), "E_ARGUMENT_KIND")
        self.verify(self.policy.replace("policy:Text", "policy:Missing"), "E_NAME")
        self.verify(self.policy.replace("requires context policy:Text",
                    "signature V {function f():Text} requires context policy:V").replace("p:Text", "p:V"),
                    "E_ARGUMENT_KIND")

    def test_selector(self):
        for target, expected in (("w.m.*", [["w", "m"]]), ("w.*", [["w"]]),
                                 ("w.m.*, w.m.*", [["w", "m"], ["w", "m"]])):
            d = self.verify(self.authority.replace("w.m.*", target))
            paths = [c["selection"]["path"] for t in d.analyze("a")["analysis_targets"]
                     for c in t.get("configuration", [])]
            self.assertEqual(paths, [["db"]] + expected)
        for old, new, error in (
            ("authority db", "authority w.m", "E_CONFIGURATION_KIND"),
            ("w.m.*", "w.unknown.*", "E_MEMBER"),
            ("public create", "private create", "E_VISIBILITY"),
        ):
            self.verify(self.authority.replace(old, new), error)
