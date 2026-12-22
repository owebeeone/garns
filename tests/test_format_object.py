"""Stored collection defaults keep format context in both compiler modes."""
import unittest

from garns import parse_document
from garns._snapshot import snapshots


class FormatObject(unittest.TestCase):
    def both(self, body, valid=True, prefix=""):
        source = prefix + " world W {" + body + "} create W as w build mainBuild {world w}"
        for reverse in (False, True):
            session = snapshots({"a": parse_document(source, "a")})
            check, analyze = session.check, lambda: session.analyze("a")
            for call in ((analyze, check, analyze) if reverse else (check, analyze, check)):
                report = call()
                with self.subTest(body=body, mode=report["mode"]):
                    self.assertEqual(report["exit_code"] == 0, valid, report["diagnostics"])
                    self.assertEqual(bool(report["diagnostics"]), not valid)

    def test_wrapped_recursive_object(self):
        for ty in ("J", "Document", "optional[Outer]"):
            self.both('value J=Text|list[J]|object[Text,J] format Document:J {} '
                      'format Outer:Document {unique_text_keys} record R {x:' + ty +
                      ' default {first="one",second=[{third="two"}]}}')

    def test_format_scope(self):
        self.both('create M as m type J=Integer record R {x:m.F default {label="value"}}',
                  prefix='module M {public primitive Stamp {base Text} '
                         'public value J=Text|Stamp|object[Text,J] public format F:J {}}')

    def test_item_checks(self):
        for literal in ('{x=true}', '{x="ok",x="again"}', '{x=unknown}', '{x={a=true}}'):
            self.both('format F:object[Text,Text] {unique_text_keys} record R {v:F default '
                      + literal + '}', False)

    def test_invalid_carrier(self):
        for ty in ("Text", "object[Integer,Text]", "object[Text,Text]|object[Text,Integer]"):
            self.both('value J=' + ty + ' format F:J {} record R {v:F default {k="v"}}', False)

    def test_alias_and_mixed_values(self):
        self.both('value J=null|Boolean|ExactNumber|Text|list[J]|object[Text,J] '
                  'format F:J {} type Alias=F record R {v:Alias default {k=[2,true,"text",null]}}')

    def test_no_format_bypass(self):
        for declaration in ('format F:object[Text,Text] {max_bytes 1}', 'format F:G {} format G:F {}'):
            self.both(declaration + ' record R {v:F default {k="value"}}', False)

    def test_empty_children_keep_format_limits(self):
        for kind, literal in (("object[Text,Text]", "{}"), ("list[Text]", "[]")):
            for limit in ("", "max_bytes 1"):
                self.both("format G:" + kind + " {" + limit + "} format F:object[Text,G] {} "
                          "record R {v:F default {k=" + literal + "}}", not limit)
