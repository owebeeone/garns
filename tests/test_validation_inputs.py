"""Typed validation inputs and dependencies without callback execution."""
import unittest

from garns import parse_document
from garns._snapshot import snapshots
from garns.resolved_graph import from_graph_json


def docs(source):
    return snapshots({"a": parse_document(source, "a")})


def world(body):
    return docs("world W {" + body + "} create W as w build mainBuild {world w}")


class ValidationInputs(unittest.TestCase):
    provider = "signature S {function values():list[Text]} requires context options:S "
    rule = "intent I:Text requires $ in options.values()"

    def both(self, body, code=None):
        d = world(body)
        for r in d.analyze("a"), d.check(), d.analyze("a"):
            self.assertEqual([x["code"] for x in r["diagnostics"]], [code] if code else [])
            self.assertEqual(r["exit_code"], int(bool(code)))
        return d

    def test_membership(self):
        for tail in "", " and $ in options.values()":
            d = self.both(self.provider + self.rule + tail)
            edges = d.analyze("a")["reference_edges"]
            self.assertEqual([(e["origin"]["name"], e["target"]["name"]) for e in edges],
                             [("I", "values")])
        for before, after, code in [
            ("list[Text]", "list[Integer]", "E_TYPE"), ("list[Text]", "Text", "E_TYPE"),
            ("function values()", "function values(x:Text)", "E_ARGUMENT_KIND"),
            (".values()", ".values(1)", "E_ARGUMENT_KIND"),
            (".values()", ".missing()", "E_MEMBER"), ("options.", "S.", "E_TYPE"),
        ]:
            with self.subTest(after=after):
                self.both((self.provider + self.rule).replace(before, after), code)

    def test_binding(self):
        base = "module M[type T] {" + self.provider + self.rule.replace("I:Text", "I:T") + "}"
        self.assertEqual(docs(base).check(True)["exit_code"], 3)
        good, bad = "create M[Text] as good ", "create M[Integer] as bad "
        self.assertEqual(docs(base + good).check()["exit_code"], 0)
        for order in good + bad, bad + good:
            self.assertEqual([x["code"] for x in docs(base + order).check()["diagnostics"]], ["E_TYPE"])

    def test_open_result_constructor(self):
        body = self.provider.replace("list[Text]", "T") + self.rule
        base = "world M[type T] {" + body + "} "
        self.assertEqual(docs(base).check(True)["exit_code"], 3)
        good = "create M[list[Text]] as w "
        d = docs(base + good + "build mainBuild {world w}")
        self.assertEqual(d.check()["exit_code"], 0)
        self.assertEqual(d.analyze("a")["exit_code"], 0)
        for ty in "Text", "list[Integer]":
            bad = "create M[" + ty + "] as b "
            for order in good + bad, bad + good:
                self.assertEqual([x["code"] for x in docs(base + order).check()["diagnostics"]], ["E_TYPE"])
        wrong = docs(base.replace("values():T", "values():optional[T]"))
        self.assertEqual(wrong.check()["exit_code"], 1)

    def test_known_record_constructor(self):
        for payload in "T", "Text":
            provider = self.provider.replace("list[Text]", "R[" + payload + "]")
            d = docs("world M[type T] {record R[type U] {v:U} " + provider + self.rule + "}")
            self.assertEqual([x["code"] for x in d.check()["diagnostics"]], ["E_TYPE"])

    def test_projection(self):
        prefix = "record R {v:Integer} intent I:R requires "
        d = self.both(prefix + "$.v >= 0 and $.v == $.v")
        raw = d.checked_graph("a").to_json()
        self.assertEqual(from_graph_json(raw).to_json(), raw)
        self.both(prefix + "$.bad >= 0", "E_MEMBER")
        self.both(prefix + "$.v", "E_TYPE")
        self.both(prefix + '$.v == "0"', "E_TYPE")
        self.both(prefix + "$.v.other == 1", "E_MEMBER")
