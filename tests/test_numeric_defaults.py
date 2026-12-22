"""Stored decimal literals are checked against the declared destination."""
import unittest

from garns import parse_document
from garns._snapshot import snapshots


def docs(source):
    return snapshots({"a": parse_document(source, "a")})


class NumericDefaults(unittest.TestCase):
    def both(self, ty, literal, error=None, prefix=""):
        source = "world W {" + prefix + "record R {x:" + ty + " default " + literal
        d = docs(source + "}} create W as w build mainBuild {world w}")
        for r in d.check(), d.analyze("a"), d.check():
            self.assertEqual([x["code"] for x in r["diagnostics"]], [error] if error else [])
            self.assertEqual(r["exit_code"], int(bool(error)))
            if error == "E_CONSTANT_INVALID_VALUE":
                self.assertEqual(r["diagnostics"][0]["column"], source.index("default ") + 9)

    def test_destinations(self):
        for ty in "Float64", "optional[Float64]", "ExactNumber", "optional ExactNumber":
            for value in "0", "0.0", "-1", "1.00", "-(0.1)", "125e-2":
                with self.subTest(ty=ty, value=value):
                    self.both(ty, value)
        self.both("ExactNumber", "123456789012345678901234567890.01234567890123456789")
        self.both("ExactNumber", "-1e-99999999999999999999999999999999999999999")
        self.both("Float64", "5e-324")
        self.both("Float64", "-0.0")
        self.both("A", "0.25", prefix="type A=optional[Float64] ")
        self.both("optional[F]", "0.5", prefix="intent I:Float64 format F:I {} ")

    def test_integer_exactness(self):
        for n in "9007199254740991", "9007199254740992", "9007199254740994", "1e22":
            self.both("Float64", n)
        for n in ("9007199254740993", "-9007199254740993.0", "9007199254740993e0",
                  "90071992547409930e-1", "1e23", "1e309", "1e-324", "-2e-324"):
            with self.subTest(value=n):
                self.both("Float64", n, "E_CONSTANT_INVALID_VALUE")
                self.both("ExactNumber", n)
        self.both("Integer", "9" * 100)

    def test_restricted_to_numeric_field_literals(self):
        for ty, value in [("Boolean", "0"), ("optional Text", "false"), ("Float64", "1+1")]:
            self.both(ty, value, "E_CONSTANT_OPERAND_TYPE")
        self.both("Integer", "1.5", "E_CONSTANT_UNSUPPORTED")
        self.both("Float64", "0.1+0.2", "E_CONSTANT_UNSUPPORTED")
        for value in "1", "0.1":
            d = docs("module M[value n:Float64] {} create M[" + value + "] as m")
            self.assertEqual(d.check()["exit_code"], 1)

    def test_binding(self):
        base = "module M[type T] {record R {x:optional[T] default 9007199254740993.0}} "
        self.assertEqual(docs(base).check(True)["exit_code"], 3)
        good = "create M[ExactNumber] as a "
        bad = "create M[Float64] as b "
        self.assertEqual(docs(base + good).check()["exit_code"], 0)
        for order in good + bad, bad + good:
            d = docs(base + order)
            for r in d.check(), d.check():
                self.assertEqual([x["code"] for x in r["diagnostics"]], ["E_CONSTANT_INVALID_VALUE"])
