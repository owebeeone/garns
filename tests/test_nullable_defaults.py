"""Stored null and present-list checks keep the declared field type."""
import unittest

from garns import parse_document
from garns._snapshot import snapshots


def docs(source):
    return snapshots({"a": parse_document(source, "a")})


class NullableDefaults(unittest.TestCase):
    def both(self, ty, value, code=None):
        source = ("world W {intent I:Text record R {x:" + ty + " default " + value +
                  "}} create W as w build mainBuild {world w}")
        d = docs(source)
        for r in d.check(), d.analyze("a"), d.check():
            self.assertEqual([x["code"] for x in r["diagnostics"]], [code] if code else [])
            self.assertEqual(r["exit_code"], int(bool(code)))
        return d

    def test_absence(self):
        for ty in "optional[I]", "optional[optional[I]]", "null|Text", "optional[list[Text]]":
            self.both(ty, "(null)")
        for ty in "I", "list[optional[I]]", "Text":
            self.both(ty, "null", "E_CONSTRAINT")
        self.both("optional[Missing]", "null", "E_NAME")

    def test_dependent_absence(self):
        base = "module M[type T] {record R {x:T default null}} "
        self.assertEqual(docs(base).check(True)["exit_code"], 3)
        good, bad = "create M[optional[Text]] as x ", "create M[Text] as y "
        self.assertEqual(docs(base + good).check()["diagnostics"], [])
        for uses in good + bad, bad + good:
            self.assertEqual([x["code"] for x in docs(base + uses).check()["diagnostics"]], ["E_CONSTRAINT"])
        pending = docs(base.replace("x:T", "x:optional[T]"))
        self.assertEqual(pending.check()["exit_code"], 0)
        self.assertEqual(pending.check(True)["exit_code"], 3)
        self.assertEqual(docs(base.replace("x:T", "x:list[T]")).check()["exit_code"], 1)

    def test_lists(self):
        for ty in "list[optional[Text]]", "list[optional[I]]", "optional[list[optional[I]]]":
            self.both(ty, '["x","y"]')
            self.both(ty, "[]")
            self.both(ty, "[null]")
            self.both(ty, '[null,"x",null]')
            self.both(ty, '["x",missing]', "E_NAME")
            report = self.both(ty, '["x",1]', "E_CONSTANT_OPERAND_TYPE").check()
            self.assertEqual(report["diagnostics"][0]["column"], len("world W {intent I:Text record R {x:" + ty + ' default ["x",') + 1)
        self.both("list[Text]", "[null]", "E_CONSTRAINT")
        self.both("list[list[optional[I]]]", '[["x"],["y"]]')

    def test_list_binding(self):
        base = 'module M[type T] {record R {x:list[optional[T]] default ["x"]}} '
        self.assertEqual(docs(base).check(True)["exit_code"], 3)
        self.assertEqual(docs(base + "create M[Text] as a").check()["exit_code"], 0)
        self.assertEqual(docs(base + "create M[Integer] as a").check()["exit_code"], 1)
        self.assertEqual(docs(base.replace('["x"]', '["x",missing]')).check()["diagnostics"][0]["code"], "E_NAME")

    def test_dependent_item_keeps_known_siblings(self):
        prefix = "module M[value a:Text] {record R {x:list[optional[Text]] default "
        for items in "[a,1]", "[1,a]":
            source = prefix + items + "}}"
            r = docs(source).check()
            self.assertEqual([(x["code"], x["column"]) for x in r["diagnostics"]],
                             [("E_CONSTANT_OPERAND_TYPE", source.index("1") + 1)])
        d = docs(prefix + '[a,"x"]}}')
        self.assertEqual(d.check()["exit_code"], 0)
        self.assertEqual(d.check(True)["exit_code"], 3)

    def test_transparent_list_and_element(self):
        for ty in "list[O]", "L", "optional[L]":
            prefix = "type O=optional[Text] type L=list[O] record R {x:" + ty + " default "
            for value in '["s"]', "[1]":
                d = docs("world W {" + prefix + value +
                                 "}} create W as w build mainBuild {world w}")
                for r in d.check(), d.analyze("a"), d.check():
                    self.assertEqual([x["column"] for x in r["diagnostics"]],
                                     [len("world W {" + prefix) + 2] if value == "[1]" else [])
