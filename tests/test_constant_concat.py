"""Constant text concatenation at a stored field boundary."""
import unittest

from garns import parse_document
from garns._snapshot import snapshots


class ConstantConcat(unittest.TestCase):
    def test_stored_text(self):
        for value, expected in (
            (r'"{\"title\":" ++ "\"hello\"}" ++ ""', None),
            ('"e" ++ "\\u0301" ++ "!"', None),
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
