"""Keyless is contextual syntax and a template selection constraint."""
import unittest

from garns import parse_document, ValidationError
from garns._snapshot import snapshots


class KeylessResource(unittest.TestCase):
    def test_contextual_marker(self):
        parse_document("module M {type keyless=Text type Alias=keyless "
                       "record R {keyless:Alias} public keyless // link\n resource L of R {}}")
        parse_document("module M {type keyless=Text type Alias=keyless "
                       "resource R of Row {identity(id) supplied}}")
        for invalid in ("keyless record R {}", "keyless keyless resource R {}",
                        "keyless resourceful R {}", "keyless module M {}"):
            with self.subTest(invalid=invalid), self.assertRaises(ValidationError):
                parse_document("module M {" + invalid + "}")

    def test_selection_retains_declared_result(self):
        keyed = "specialize[target K:resource] module Pick[K] {public alias Result=Integer}"
        keyless = "specialize[target L:keyless resource] module Pick[L] {public alias Result=Text}"
        for order in ((keyed, keyless), (keyless, keyed)):
            for value, valid in (('"text"', True), ("1", False)):
                program = (
                    "module Pick[target R]; " + " ".join(order) +
                    " world W {record Row {id:Integer} resource Items of Row {identity(id) supplied}"
                    " public keyless resource Links of Row {}"
                    " record Box {x:Pick[Links].Result default " + value +
                    " y:Pick[Items].Result default 1}} create W as w build mainBuild {world w}"
                )
                session = snapshots({"a": parse_document(program, "a")})
                for result in session.analyze("a"), session.check(), session.analyze("a"):
                    self.assertEqual(result["complete"], valid, result["diagnostics"])
                    self.assertEqual([d["code"] for d in result["diagnostics"]],
                                     [] if valid else ["E_CONSTANT_OPERAND_TYPE"])
