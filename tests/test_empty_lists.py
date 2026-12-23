"""Admission of empty stored lists without evaluating a codec or a template."""
import unittest

from garns import parse_document
from garns._snapshot import snapshots


def docs(source):
    return snapshots({"a": parse_document(source, "a")})


class EmptyLists(unittest.TestCase):
    def both(self, body, error=None, prefix=""):
        session = docs(prefix + "world App {" + body + "} create App as app build mainBuild {world app}")
        for report in session.check(), session.analyze("a"), session.check():
            with self.subTest(body=body, mode=report["mode"]):
                codes = [d["code"] for d in report["diagnostics"]]
                if error:
                    self.assertIn(error, codes)
                    self.assertNotEqual(report["exit_code"], 0)
                else:
                    self.assertEqual(codes, [])
                    self.assertEqual(report["exit_code"], 0)

    def test_format(self):
        for ty in ("F", "G", "optional[G]", "Text|F", "F|Text"):
            self.both("value J=null|Text|object[Text,J]|list[J] format F:J {} "
                      "format G:F {} record R {x:" + ty + " default ([])}")
        self.both("create V as v type J=Text record R {x:v.F default []}",
                  prefix="module V {public type J=Text|list[J] public format F:J {}} ")

    def test_invalid_shapes(self):
        for ty in ("Text", "object[Text,Integer]", "F"):
            self.both("format F:Text {} record R {x:" + ty + " default []}", "E_CONSTANT_INVALID_VALUE")
        self.both("format F:G {} format G:F {} record R {x:F default []}", "E_CONSTANT_INVALID_VALUE")
        self.both("format F:Missing {} record R {x:F default []}", "E_NAME")
        self.both('record R {x:list[Integer] default ["a"]}', "E_CONSTANT_OPERAND_TYPE")
        self.both("type J=Text|object[Text,J] record R {x:J default []}", "E_CONSTRAINT")

    def test_constant_list_arguments_need_a_materializable_element_type(self):
        prefix = ("module Types {public intent Limit:Integer requires $>=0 "
                  "public record R {id:Integer} public type Id=Integer} "
                  "module F[type T,value V:list[T]] {} ")
        error = "E_CONSTANT_OPERAND_TYPE"
        for specialization in ("", "specialize[type U] module F[U,[]] {} "):
            declarations = prefix + specialization
            for ty, value, expected in [
                ("Types.Limit", "[]", error), ("Types.R", "[]", error),
                ("list[Types.Limit]", "[]", error), ("list[Types.Limit]", "[[]]", error),
                ("Types.Id", "[]", None), ("list[Integer]", "[[]]", None),
                ("Boolean", "[]", None), ("Text", "[]", None),
            ]:
                with self.subTest(ty=ty, value=value, specialization=specialization):
                    use = f"create F[{ty},{value}] as selected"
                    self.both(use, expected, declarations)
                    if expected:
                        report = docs(declarations + "export " + use).check(True)
                        self.assertEqual(report["exit_code"], 1)
                        self.assertEqual([d["code"] for d in report["diagnostics"]], [expected])

    def test_plain_and_optional(self):
        for ty in ("list[Text]", "optional[list[Integer]]", "optional L", "L|Text", "Text|L"):
            self.both("type L=list[Text] record R {x:" + ty + " default []}")

    def test_projected(self):
        for ty, error in (("Text|list[J]", None), ("Text", "E_CONSTANT_INVALID_VALUE")):
            prefix = ("module V {public type J=" + ty + "} "
                      "module M[module S:V.Surface] {record R {x:S.J default []}} ")
            session = docs(prefix)
            for report, status in ((session.check(), 0), (session.check(True), 3 if error else 0),
                                   (session.check(), 0)):
                self.assertEqual(report["exit_code"], status)
                roles = [p["role"] for p in report["dependent_obligations"]]
                self.assertEqual("field default" in roles, bool(error))
            self.both("create M[V] as store", error, prefix)

    def test_dependent(self):
        for ty in ("T", "optional[T]", "F"):
            prefix = "module M[type T] {format F:T {} record R {x:" + ty + " default []}} "
            self.assertEqual(docs(prefix).check(True)["exit_code"], 3)
            good = "create M[list[Integer]] as good "
            bad = "create M[Text] as bad "
            self.both(good, prefix=prefix)
            for body in (good + bad, bad + good):
                self.both(body, "E_CONSTANT_INVALID_VALUE", prefix)
        report = docs("module M[type T] {record R {x:object[Text,T] default []}}").check()
        self.assertEqual(report["exit_code"], 1)
