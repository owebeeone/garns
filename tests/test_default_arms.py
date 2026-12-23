"""Stored default checks against independent synthetic controls."""
import unittest

from garns import parse_document
from garns._snapshot import snapshots


class DefaultArms(unittest.TestCase):
    def both(self, body, good=True):
        src = "world W {" + body + "} create W as w build mainBuild {world w}"
        docs = snapshots({"a": parse_document(src, "a")})
        for result in docs.check(), docs.analyze("a"), docs.analyze("a"), docs.check():
            self.assertEqual(result["exit_code"], int(not good), (body, result["diagnostics"]))
            self.assertEqual(bool(result["diagnostics"]), not good)
            if good:
                self.assertTrue(result["complete"], body)

    def test_number_and_enum(self):
        for arms in ("ExactNumber|E", "E|ExactNumber"):
            start = "enum E {a} type U=" + arms + " "
            self.both(start + "record R {n:U default 0 x:U default -1.75 y:U default E.a}")
            self.both(start + 'record R {x:U default "0"}', False)
            rule = "intent Price:U requires $==E.a or ($> -10 and $<10 and $%0.01==0) "
            for ty in ("Price", "optional[Price]"):
                for val in ("0", "0.0", "1e-2", "9.9900", "-9.99", "0e99999999999999999999999",
                            "10", "-10", "1.001", "1e-300", "9.99000000000000000001", "1e300"):
                    self.both(start + rule + f"record R {{x:{ty} default {val}}}",
                              val in ("0", "0.0", "1e-2", "9.9900", "-9.99", "0e99999999999999999999999"))

    def test_no_unproven_conversion(self):
        for arms in ("ExactNumber|Float64", "Float64|ExactNumber"):
            self.both(f"type U={arms} record R {{x:U default 1.2}}", False)
        self.both("enum E {a} type U=ExactNumber|E intent Price:U requires $==E.a "
                  "record R {x:Price default 0}", False)

    def test_bounded_text_format(self):
        start = 'format F:Text {} intent B:F requires length($)<=2 '
        for ty in ("B", "optional[B]"):
            for val, good in [('""', True), ('"éa"', True), ('"abc"', False),
                              ('"\\u0061b"', True), ('false', False), ('null', ty != "B")]:
                self.both(start + f"record R {{x:{ty} default {val}}}", good)
        self.both('format F:Text {} intent B:F requires length($)>0 and length($)<=4 '
                  'record R {x:B default ""}', False)

    def test_closed_proofs_only(self):
        start = "enum E {a} type U=ExactNumber|E intent Price:U requires $==E.a or "
        for req, good in (("(-2<=$ and 2>=$)", True), ("(-2<$ and 2>$)", False),
                          ("($%0.1==0)", True), ("($%0.3==0)", False)):
            self.both(start + req + " record R {x:Price default -2}", good)
        self.both('format F:Text {} intent B:F requires length($)<=254 '
                  'record R {x:B default "' + 'x'*255 + '"}', False)
        self.both('format F:Text {} intent B:F requires length($)<=254 '
                  'record R {x:B default "' + 'x'*254 + '"}')

    def test_alias_of_optional(self):
        for start, good, bad in [
            ("format F:Text {} intent B:F requires length($)<=2 ", '""', '"abc"'),
            ("enum E {a} type U=ExactNumber|E intent B:U requires $==E.a or ($<1) ", "0", "1"),
        ]:
            for alias in ("type X=optional[B] ", "type A=B type Y=optional[A] type X=Y "):
                self.both(start + alias + f"record R {{x:X default {good}}}")
                self.both(start + alias + f"record R {{x:X default {bad}}}", False)

    def test_format_properties(self):
        start = 'format F:Text {max_bytes 1} intent B:F requires length($)<=2 '
        for ty in ("B", "optional[B]"):
            for val in ('"ab"', '"é"'):
                self.both(start + f"record R {{x:{ty} default {val}}}", False)

    def test_evaluated_text_length(self):
        for base in ("Text", "F"):
            start = f"format F:Text {{}} intent Tiny:{base} requires 1<=length($) and length($)<=6 "
            for expr, good in (
                ('"fooABC"', True), ('"fooABCD"', False),
                ('"foo" + "ABC"', True), ('"foo" ++ "ABCD"', False),
                ('("fo" ++ "o") + "ABC"', True), ('"" + ""', False),
                (r'"abcde" + "e" + "\u0301"', True),
                ('"é" + "世界abc"', True), ('"foo" + 1', False),
            ):
                with self.subTest(base=base, expr=expr):
                    self.both(start + f"record R {{x:Tiny default {expr}}}", good)
        self.both(start + 'type A=optional[Tiny] record R {x:A default "foo" + "ABC"}')
        self.both(start + 'type A=optional[Tiny] record R {x:A default "foo" + "ABCD"}', False)
        self.both(start.replace("F:Text {}", "F:Text {max_bytes 1}") +
                  'record R {x:Tiny default "a" + "b"}', False)

    def test_bound_text_length(self):
        for expr in ('T + "ABC"', 'T ++ "ABC"', 'T'):
            for arg, good in (("foo", True), ("abcd", expr == "T"), ("toolong", False)):
                src = f"""
                module M[value T:Text] {{
                    public intent Tiny:Text requires length($)<=6
                    public record R {{s:Tiny default {expr}}}
                }}
                world W {{create M["x"] as first create M["{arg}"] as second}}
                create W as w build mainBuild {{world w}}
                """
                docs = snapshots({"a": parse_document(src, "a")})
                with self.subTest(expr=expr, arg=arg):
                    for report in docs.check(), docs.analyze("a"), docs.analyze("a"), docs.check():
                        codes = [d["code"] for d in report["diagnostics"]]
                        self.assertEqual(codes, [] if good else ["E_CONSTRAINT"])
                        if report["mode"] == "library":
                            pending = report["dependent_obligations"]
                            self.assertEqual([p["parameter"] for p in pending], ["T"])
                        else:
                            self.assertEqual(report["dependent_obligations"], [])
                            self.assertEqual(report["complete"], good)
