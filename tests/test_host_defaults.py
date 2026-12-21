"""Host field defaults are executable references in the declaring environment."""
import unittest

from garns import parse_document
from garns._snapshot import snapshots


def docs(source):
    return snapshots({"a": parse_document(source, "a")})


class HostDefaults(unittest.TestCase):
    def both(self, declarations, code=None):
        session = docs("world App {" + declarations + "} create App as app build mainBuild {world app}")
        for report in session.check(), session.analyze("a"), session.check():
            with self.subTest(mode=report["mode"], source=declarations):
                if code:
                    self.assertIn(code, [d["code"] for d in report["diagnostics"]])
                else:
                    self.assertEqual(report["exit_code"], 0, report["diagnostics"])

    def test_context_slots(self):
        host = "signature Clock {function now():Text} requires context clock:Clock "
        for ty in ("Text", "optional Text", "optional[Text]"):
            self.both(host + "record R {x:" + ty + " default clock.now()}")
        self.both(host + "record R {x:Integer default clock.now()}", "E_TYPE")
        self.both(host + "record R {x:Text default clock.missing()}", "E_MEMBER")
        self.both(host + "record R {x:Text default clock.now(1)}", "E_ARGUMENT_KIND")

    def test_call_results(self):
        for actual, required in [("list[Text]", "list[Integer]"), ("optional Text", "Text"),
                                 ("Integer", "optional Text")]:
            self.both("signature S {function next():" + actual + "} requires context c:S "
                      "record R {x:" + required + " default c.next()}", "E_TYPE")

    def test_host_parameter(self):
        host = "requires pure function make(x:Text):Text "
        self.both(host + 'record R {x:Text default make("hi")}')
        self.both(host + "record R {x:Text default make(1)}", "E_CONSTANT_OPERAND_TYPE")

    def test_open_and_bound_callback(self):
        base = ("module M[type T] {signature S {function next():T} requires context c:S "
                "record R {x:Text default c.next()}} ")
        for arg, status in [("Text", 0), ("Integer", 1)]:
            session = docs(base + "export create M[" + arg + "] as item")
            self.assertEqual(session.check()["exit_code"], status)
            self.assertEqual(session.check(True)["exit_code"], status or 3)

    def test_signature_environment_and_same_named_owners(self):
        base = ("module Types {public intent Id:Text public signature S {function f():Id}} "
                "create Types as t create Types as u module M {requires context c:t.S ")
        for owner, status in [("t", 0), ("u", 1)]:
            source = base + "record R {id:" + owner + ".Id default c.f()}}"
            self.assertEqual(docs(source).check()["exit_code"], status)

    def test_intent_accepts_its_carrier_only(self):
        base = "intent Label:Text requires length($)<=12 intent Other:Text "
        for result, code in [("Text", None), ("Other", "E_TYPE"), ("Integer", "E_TYPE")]:
            self.both(base + "requires pure function make():" + result +
                      " record R {name:Label default make()}", code)

    def test_generic_argument(self):
        base = "module M[type T] {requires pure function f(x:T):Text record R {id:Text default f(1)}} "
        for arg, status in [("Integer", 0), ("Text", 1)]:
            session = docs(base + "export create M[" + arg + "] as item")
            self.assertEqual(session.check()["exit_code"], status)
            self.assertEqual(session.check(True)["exit_code"], status or 3)

    def test_applied_intent_scope(self):
        for member, failure in [("default f()", "E_TYPE"), ("rule:length(x)<=5", "E_COLLECTION_TYPE")]:
            declaration = "intent I[type U]:U "
            if member.startswith("default"):
                declaration += "requires pure function f():Text "
            self.both("type U = Text " + declaration + "record R {x:I[Integer] " + member + "}", failure)
            self.both(declaration + "record R {x:I[Text] " + member + "}")

    def test_pending_inputs_and_carriers(self):
        for base, good, bad in [
            ("module M[type T] {intent I:T requires pure function f():Text "
             "record R {x:I default f()}} ", "Text", "Integer"),
            ("module M[type T,value V:T] {requires pure function f(x:Text):Text "
             "record R {id:Text default f(V)}} ", 'Text,"a"', "Integer,1"),
        ]:
            for args, status in [("", 0), (good, 0), (bad, 1)]:
                with self.subTest(base=base, args=args):
                    session = docs(base + ("export create M[" + args + "] as m" if args else ""))
                    for strict in (True, False, True):
                        report = session.check(strict)
                        self.assertEqual(report["exit_code"], status or (3 if strict else 0))
                        self.assertTrue(report["dependent_obligations"])
