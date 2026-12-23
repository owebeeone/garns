"""Constant text concatenation at a stored field boundary."""
import unittest

from garns import parse_document
from garns._snapshot import snapshots


class ConstantConcat(unittest.TestCase):
    def test_stored_text(self):
        for value, expected in (
            (r'"{\"title\":" ++ "\"hello\"}" ++ ""', None),
            ('"e" ++ "\\u0301" ++ "!"', None),
            ('"x" + true', 'E_CONSTANT_OPERAND_TYPE'),
            ('1 + "x"', 'E_CONSTANT_OPERAND_TYPE'),
            ('"x" ++ true', 'E_CONSTANT_OPERAND_TYPE'),
            ('1 ++ 2', 'E_CONSTANT_OPERAND_TYPE'),
            ('"x" ++ missing', 'E_NAME'),
        ):
            src = ("world W {record R {s:Text default " + value +
                   "}} create W as w build mainBuild {world w}")
            docs = snapshots({"a": parse_document(src, "a")})
            for result in docs.check(), docs.analyze("a"), docs.analyze("a"), docs.check():
                self.assertEqual(result["exit_code"], int(bool(expected)), value)
                self.assertEqual([d["code"] for d in result["diagnostics"]],
                                 [expected] if expected else [], value)
                if not expected:
                    self.assertTrue(result["complete"], value)

    def test_dependent_and_closed_addition(self):
        src = """
        module Tag[public value Name:Text] {}
        module M[value T:Text] {
            public record R {id:Integer}
            public resource Rs of R target_name Tag[T + "ABC"] {identity(id) supplied}
        }
        world W {create M["x" + "yz"] as m create M["other"] as n}
        create W as w build mainBuild {world w}
        """
        for op in ("+", "++"):
            docs = snapshots({"a": parse_document(src.replace("+", op), "a")})
            for report in docs.check(), docs.analyze("a"), docs.check():
                self.assertTrue(report["complete"], report["diagnostics"])
            wire = docs.checked_graph("a").to_json()
            for value in ("xyzABC", "otherABC"):
                self.assertIn('"' + value + '"', wire)

    def test_runtime_text_cannot_supply_a_constant_argument(self):
        src = """
        module Tag[public value Name:Text] {}
        world W {
            requires value name:Text
            record R {id:Integer}
            resource Rs of R target_name Tag[name + "ABC"] {identity(id) supplied}
        }
        create W as w build mainBuild {world w}
        """
        docs = snapshots({"a": parse_document(src, "a")})
        report = docs.analyze("a")
        self.assertIn("E_CONSTANT_RUNTIME", [d["code"] for d in report["diagnostics"]])
