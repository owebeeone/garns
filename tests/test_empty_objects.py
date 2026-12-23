"""Admission of empty stored objects without evaluating a codec or a template."""
import unittest

from garns import parse_document
from garns._snapshot import snapshots


def docs(source):
    return snapshots({"a": parse_document(source, "a")})


class EmptyObjects(unittest.TestCase):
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

    def test_object_and_optional(self):
        for ty in ("object[Text,Integer]", "optional[object[K,Text]]",
                   "optional object[Text,object[Text,Integer]]", "O", "optional[O]"):
            self.both("type K=Text type O=object[K,Text] record R {x:" + ty + " default ({})}")

    def test_format_and_provider(self):
        self.both("value J=null|Text|object[Text,J] format F:J {unique_text_keys} "
                  "format G:F {} record R {a:F default {} b:optional[G] default {}}")
        self.both("create V as v type J=Text record R {x:v.F default {}}",
                  prefix="module V {public type J=Text|object[Text,J] public format F:J {}} ")
        self.both("format F:Text {} record R {x:F default {}}", "E_CONSTRAINT")
        self.both("format F:Missing {} record R {x:F default {}}", "E_NAME")
        self.both("format F:G {} format G:F {} record R {x:F default {}}", "E_CONSTRAINT")

    def test_wrong_shape(self):
        for ty in ("Text", "optional[Integer]", "list[Text]", "object[Integer,Text]"):
            self.both("record R {x:" + ty + " default {}}", "E_CONSTRAINT")
        self.both("record R {x:object[Text,Integer] default {a=1}}")

    def test_projected_type(self):
        consumer = "module M[module S:V.Surface] {record R {x:S.J default {}}} "
        for ty, error in (("Text|object[Text,J]", None), ("Text", "E_CONSTRAINT")):
            prefix = "module V {public type J=" + ty + "} " + consumer
            report = docs(prefix).check(True)
            self.assertEqual(report["exit_code"], 3 if error else 0)
            roles = [p["role"] for p in report["dependent_obligations"]]
            self.assertEqual("field default" in roles, bool(error))
            self.both("create M[V] as store", error, prefix)

    def test_parameters(self):
        for ty in ("T", "optional[T]", "F"):
            source = "module M[type T] {format F:T {} record R {x:" + ty + " default {}}} "
            self.assertEqual(docs(source).check(True)["exit_code"], 3)
            for binding, status in (("Text", 1), ("object[Text,Integer]", 0)):
                self.assertEqual(docs(source + f"export create M[{binding}] as m").check()["exit_code"], status)
        for ty in ("list[T]", "optional[list[T]]", "object[Integer,T]", "object[list[T],Text]"):
            report = docs("module M[type T] {record R {x:" + ty + " default {}}}").check()
            self.assertIn("E_CONSTRAINT", [d["code"] for d in report["diagnostics"]])
        source = "module M[type T] {record R {x:object[T,Integer] default {}}} "
        self.assertEqual(docs(source).check(True)["exit_code"], 3)
        for key, status in (("Text", 0), ("Integer", 1)):
            self.assertEqual(docs(source + f"export create M[{key}] as m").check()["exit_code"], status)

    def test_transparent_key_shapes(self):
        for shape in ("list[T]", "optional[T]", "object[Text,T]"):
            for key in (shape, "K", "A"):
                source = ("module M[type T] {type K=" + shape + " type A=K "
                          "record R {x:object[" + key + ",Text] default {}}}")
                session = docs(source)
                for report in session.check(), session.check(True), session.check():
                    with self.subTest(shape=shape, key=key):
                        self.assertEqual(report["exit_code"], 1)
                        self.assertIn("E_CONSTRAINT", [d["code"] for d in report["diagnostics"]])
        source = "module M[type T] {type K=T type A=K record R {x:object[A,Text] default {}}} "
        self.assertEqual(docs(source).check(True)["exit_code"], 3)
        self.assertEqual(docs(source + "export create M[Text] as m").check()["exit_code"], 0)
        self.both("type K=Text type A=K record R {x:object[A,Text] default {}}")
