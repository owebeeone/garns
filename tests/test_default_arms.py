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
