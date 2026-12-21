"""Parity for scalar record rules in library and selected sessions."""
import unittest

from garns import parse_document
from garns._snapshot import snapshots


class RecordRules(unittest.TestCase):
    def both(self, body, valid):
        source = ("world App {" + body + "} create App as app build mainBuild {world app}")
        docs = snapshots({"a": parse_document(source, "a")})
        for result in docs.check(), docs.analyze("a"), docs.check():
            with self.subTest(mode=result["mode"], body=body):
                if valid:
                    self.assertEqual(result["diagnostics"], [])
                    self.assertEqual(result["exit_code"], 0)
                else:
                    self.assertIn("E_COLLECTION_TYPE", [d["code"] for d in result["diagnostics"]])

    def test_scalar_bounds_and_literals(self):
        self.both("intent Id:Integer intent Label:Text record R {"
                  "id:Id title:Label status:Text active:Boolean "
                  "rule:id >= -9223372036854775808 and id <= 9223372036854775807 "
                  "rule:length(title) <= 255 rule:status == \"open\" or active == true}", True)

    def test_guarded_payload(self):
        self.both("record R {name:optional[Text] x:optional Integer "
                  "rule:absent(name) or length(name) <= 24 "
                  "rule:absent(x) or (x >= -1 and x <= 20)}", True)

    def test_wrong_guards_and_operands(self):
        for rule in ("absent(a) and length(a) <= 20", "absent(a) or length(b) <= 20",
                     "absent(a) or length(a) <= 20 rule:length(a) <= 20",
                     "length(n) <= 20", "length(missing) <= 1", "n == \"hi\"",
                     "n == true", "n >= false", "length(s)", "s >= 1", "s == n"):
            self.both("record R {a:optional Text b:optional Text n:Integer s:Text rule:"
                      + rule + "}", False)

    def test_field_equality_preserves_declared_identity(self):
        for expr in ("a == b", "(a) == b", "a != (b)"):
            self.both("intent A:Text intent B:Text record R {a:A b:B rule:" + expr + "}", False)
        source = "module M {record R[type T] {x:T rule:x==x}}"
        self.assertEqual(snapshots({"a": parse_document(source, "a")}).check()["diagnostics"], [])

    def test_dependent_rule_rechecked_per_binding(self):
        definition = "module M[type T] {record R {x:T rule:x>=1}} "
        for creates, status in [
            ("", 0),
            ("export create M[Integer] as ok", 0),
            ("export create M[Text] as bad", 1),
            ("export create M[Integer] as ok export create M[Text] as bad", 1),
            ("export create M[Text] as bad export create M[Integer] as ok", 1),
        ]:
            with self.subTest(creates=creates):
                docs = snapshots({"a": parse_document(definition + creates, "a")})
                self.assertEqual(docs.check()["exit_code"], status)
                strict = docs.check(True)
                self.assertEqual(strict["exit_code"], status or 3)
                self.assertEqual(strict["dependent_obligations"][0]["role"], "record rule")
        bad = definition.replace("x>=1", "x>=1 and missing")
        self.assertEqual(snapshots({"a": parse_document(bad, "a")}).check()["exit_code"], 1)

    def test_comparison_tail_cannot_be_skipped(self):
        for rule in ("a == a == missing", "a == a == s", 's == "test" < "hi"', "a >= 1 in 2",
                     "a == a is immutable", "a is immutable == a", "a >= 1 is immutable"):
            self.both("record R {a:Integer s:Text rule:" + rule + "}", False)

    def test_guarded_equality_compares_payload_terms(self):
        for rule in ("x == a", "(x) != a", "a == (x)"):
            self.both("record R {x:optional Integer a:Integer rule:absent(x) or " + rule + "}", True)
            self.both("intent A:Integer intent B:Integer record R {x:optional A a:B "
                      "rule:absent(x) or " + rule + "}", False)
        self.both("record R {x:optional Integer a:Integer rule:absent(x) or x==a rule:x==a}", False)

    def test_open_optional_guard(self):
        definition = "module M[type T] {record R {x:optional[T] rule:absent(x) or x > 1}} "
        for suffix, status in [("", 0), ("export create M[Integer] as ok", 0),
                               ("export create M[Text] as bad", 1)]:
            docs = snapshots({"a": parse_document(definition + suffix, "a")})
            self.assertEqual(docs.check()["exit_code"], status)
            strict = docs.check(True)
            self.assertEqual(strict["exit_code"], status or 3)
            self.assertIn("record rule", [o["role"] for o in strict["dependent_obligations"]])
        invalid = definition.replace("x > 1", "missing > 1")
        self.assertEqual(snapshots({"a": parse_document(invalid, "a")}).check()["exit_code"], 1)
