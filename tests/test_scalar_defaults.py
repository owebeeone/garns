"""Stored field inputs must be checked without changing template admission."""
import unittest

from garns import parse_document
from garns._snapshot import snapshots


def docs(source):
    return snapshots({"a": parse_document(source, "a")})


class ScalarDefaults(unittest.TestCase):
    def both(self, declarations, code=None):
        session = docs("world App {" + declarations + "} create App as app build mainBuild {world app}")
        for report in session.check(), session.analyze("a"), session.check():
            with self.subTest(mode=report["mode"], source=declarations):
                if code:
                    self.assertIn(code, [d["code"] for d in report["diagnostics"]])
                else:
                    self.assertEqual(report["exit_code"], 0, report["diagnostics"])

    def test_scalar_intents(self):
        self.both('intent Label:Text requires length($)<=16 intent Count:Integer intent Flag:Boolean '
                  'record R {a:Label default "" b:Count default -1 c:Flag default true '
                  'd:optional[Label] default ("ok") e:optional Count default null}')
        self.both('intent Label:Text record R {a:Label default 1}', "E_CONSTANT_OPERAND_TYPE")
        self.both('intent Count:Integer record R {a:optional Count default "x"}',
                  "E_CONSTANT_OPERAND_TYPE")

    def test_required_input(self):
        host = "primitive Timestamp {unit day} requires value now:Timestamp "
        self.both(host + "record R {a:Timestamp default now b:optional Timestamp default (now)}")
        self.both(host + "record R {a:Text default now}", "E_TYPE")
        self.both("requires value s:Text record R {a:Integer default s}", "E_TYPE")
        self.both("intent A:Text intent B:Text requires value s:A record R {a:B default s}", "E_TYPE")

    def test_applied_carriers(self):
        self.both('intent I[type U]:U record R {x:I[Text] default "ok"}')
        self.both('type U=Text intent I[type U]:U record R {x:I[Integer] default "bad"}',
                  "E_CONSTANT_OPERAND_TYPE")

    def test_generic_defaults(self):
        for source, good, bad in [
            ("module M[type T] {intent I:T record R {x:I default 1}} ", "Integer", "Text"),
            ("module M[type T] {requires value now:T record R {x:Text default now}} ", "Text", "Integer"),
        ]:
            for binding, status in [("", 0), (good, 0), (bad, 1)]:
                session = docs(source + (f"export create M[{binding}] as m" if binding else ""))
                self.assertEqual(session.check()["exit_code"], status)
                self.assertEqual(session.check(True)["exit_code"], status or 3)

    def test_runtime_input_is_not_a_template_constant(self):
        report = docs("module Box[value V:Text] {} module M {requires value input:Text "
                      "record R {name:Text default input} create Box[input] as item}").check()
        self.assertEqual([(d["code"], d["column"]) for d in report["diagnostics"]],
                         [("E_CONSTANT_OPERAND_TYPE", 111)])

    def test_nested_optional_defaults(self):
        base = "intent I:Text requires value s:Text "
        for value in ('"ok"', "s", "null"):
            self.both(base + "record R {x:optional[optional[I]] default " + value + "}")
        self.both("intent I:Text requires value v:optional[I] "
                  "record R {x:optional[optional[I]] default v}")
        self.both("intent I:Text intent J:Text requires value v:J "
                  "record R {x:optional[optional[I]] default v}", "E_TYPE")
        self.both("intent I:Text record R {x:optional[optional[I]] default 5}",
                  "E_CONSTANT_OPERAND_TYPE")
        self.both("intent I:Text requires value n:Integer "
                  "record R {x:optional[optional[I]] default n}", "E_TYPE")
