"""Stored field union defaults in library and selected sessions."""
import unittest

from garns import parse_document
from garns._snapshot import snapshots


def documents(source):
    return snapshots({"a": parse_document(source, "a")})


class UnionDefaults(unittest.TestCase):
    def both(self, body, error=None, prefix=""):
        docs = documents(prefix + "world App {" + body + "} create App as app build mainBuild {world app}")
        for result in docs.check(), docs.analyze("a"), docs.check():
            with self.subTest(body=body, mode=result["mode"]):
                codes = [d["code"] for d in result["diagnostics"]]
                if error:
                    self.assertIn(error, codes)
                    self.assertNotEqual(result["exit_code"], 0)
                else:
                    self.assertEqual(codes, [])
                    self.assertEqual(result["exit_code"], 0)

    def test_provider_identity(self):
        prefix = ("module V {public enum E {YES,NO} public record J {x:Text} "
                  "public type U=E|J} ")
        start = "create V as v create V as w record R {x:v.U default "
        for value, code in (("v.E.YES", None), ("(v.E.NO)", None),
                            ("w.E.YES", "E_CONSTRAINT"), ("v.E.NONE", "E_MEMBER")):
            self.both(start + value + "}", code, prefix)

    def test_variant_owner(self):
        start = "enum E {YES} enum F {YES} type U=Text|E record R {x:U default "
        self.both(start + "E.YES}")
        self.both(start + "F.YES}", "E_CONSTRAINT")
        self.both(start + "E.NO}", "E_MEMBER")

    def test_arms(self):
        for ty in ("Text|Integer", "Integer|Text"):
            for value in ('"ok"', "1", "-2"):
                self.both("type U=" + ty + " record R {x:U default " + value + "}")
            for value in ("true", "null", "[]", "{}"):
                self.both("record R {x:" + ty + " default " + value + "}", "E_CONSTRAINT")
        self.both("record R {x:Text|Integer default missing}", "E_NAME")
        self.both("type U=Text|Boolean record R {x:optional U default null y:U default false}")

    def test_recursive_empty_defaults(self):
        for ty in ("null|Text|list[U]|object[Text,U]", "object[Text,U]|list[U]|Text|null"):
            self.both("value U=" + ty + ' record R {a:U default [] b:U default {} '
                      'c:U default null d:U default "ok"}')
        self.both("type U=Text|list[U] record R {x:U default {}}", "E_CONSTRAINT")
        self.both("type U=Text|object[Text,U] record R {x:U default []}", "E_CONSTRAINT")

    def test_dependent_arms(self):
        source = 'module M[type T] {type U=T|Integer record R {x:U default "ok"}}'
        self.assertEqual(documents(source).check(True)["exit_code"], 3)
        for ty, status in (("Text", 0), ("Boolean", 1)):
            docs = documents(source + " export create M[" + ty + "] as m")
            self.assertEqual(docs.check()["exit_code"], status)
        bad = 'module M[type T] {record R {x:list[T]|Integer default "bad"}}'
        self.assertEqual(documents(bad).check()["exit_code"], 1)

    def test_required_inputs(self):
        for ty, status in (("Text", 0), ("Boolean", 1)):
            docs = documents("module M {type U=Text|Integer requires value s:" + ty +
                             " record R {x:U default s}}")
            self.assertEqual(docs.check()["exit_code"], status)

    def test_typed_input_matches_whole_arm(self):
        for spelling in ("null", "optional[Text]", "Text|Integer"):
            for arm in ("A|Boolean", "Boolean|A"):
                body = ("type A=" + spelling + " requires value s:A record R {x:" +
                        arm + " default s}")
                self.both(body)
                self.assertEqual(documents("module M {" + body + "}").check(True)["exit_code"], 0)
        self.both("requires value s:null record R {x:null|Text default s}")
        self.both("requires value s:Integer record R {x:null|Text default s}", "E_TYPE")
        self.both("type A=Text|Integer requires value s:A record R {x:Text|Boolean default s}",
                  "E_TYPE")

    def test_empty_object_key(self):
        for key in ("Text", "A", "B", "Integer"):
            body = ("type A=Text type B=A record R {x:object[" + key +
                    ",Integer]|Integer default {}}")
            self.both(body, "E_CONSTRAINT" if key == "Integer" else None)
