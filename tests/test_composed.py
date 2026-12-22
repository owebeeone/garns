"""Shared runtime expression controls, with no external execution."""
import unittest

from garns import parse_document
from garns._snapshot import snapshots
from garns.resolved_graph import from_graph_json


class Composed(unittest.TestCase):
    def exercise(self, body, ok=True, graph=None):
        src = "world W {" + body + "} create W as w build mainBuild {world w}"
        doc = snapshots({"a": parse_document(src, "a")})
        for result in doc.check(), doc.analyze("a"), doc.analyze("a"), doc.check():
            self.assertEqual(result["exit_code"], int(not ok), (body, result["diagnostics"]))
            self.assertEqual(bool(result["diagnostics"]), not ok)
            if ok:
                self.assertTrue(result["complete"])
        if graph:
            wire = doc.checked_graph("a").to_json()
            self.assertEqual(from_graph_json(wire).to_json(), wire)
        elif graph is False:
            with self.assertRaisesRegex(ValueError, "E_GRAPH_UNSUPPORTED"):
                doc.checked_graph("a")
        return doc

    def test_binary64(self):
        for literal in ("0", "-1", "9007199254740994", "9007199254740993", "n", "1+1"):
            for pair in (f"x:{literal}", f"{literal}:x"):
                good = literal in ("0", "-1", "9007199254740994")
                self.exercise(f"record R {{x:Float64 n:Integer derived d:Float64=x>0?{pair}}}",
                              good, False if good else None)

    def test_presence(self):
        for ty in ("Text", "optional[Text]"):
            prefix = f"record R {{x:{ty} y:optional[Text] derived d:Text=present(x)?"
            self.exercise(prefix + 'x:""}', graph=False)
            for arms in ('y:""', 'x:y', 'x:1', 'x:missing'):
                self.exercise(prefix + arms + "}", False)
        self.exercise('record R {x:optional[Text] derived d:Text=present(x)?x:x}', False)
        self.exercise('record R {x:Text derived d=present(x,x)}', False)
        self.exercise('record R {x:Text derived d=present(x)}', graph=False)

    def test_dependencies(self):
        body = "record R {x:Float64 derived d:Float64=c>0?c:0 derived c=x-x}"
        self.exercise(body, graph=False)
        for expr in ("c", "d", 'x-"x"', "x-1"):
            self.exercise(body.replace("x-x", expr), False)
        self.exercise(body.replace("d:Float64", "d:Text"), False)
        self.exercise('record R {x:Text derived d=x>""}', False)

    def test_provider(self):
        body = ('requires pure function f(value:Text):Text '
                'record R {x:Text derived d=x!=""?x:f(x)}')
        result = self.exercise(body, graph=True).analyze("a")
        self.assertEqual([e["origin"]["name"] for e in result["reference_edges"]], ["d"])
        for expr in ("f(1)", "f()", "f(x,x)", "f(wrong=x)", "missing(x)"):
            self.exercise(body.replace("f(x)", expr), False)
        self.exercise(body.replace("f(x)", "f(f(x))"), graph=True)
        self.exercise(body.replace("):Text", "):Boolean"), False)

    def test_nested_validation(self):
        body = ("requires pure function encode(x:list[Text]):Text "
                "intent T:list[Text] requires length(encode($))<=10")
        result = self.exercise(body, graph=True).analyze("a")
        self.assertEqual([e["origin"]["name"] for e in result["reference_edges"]], ["T"])
        self.exercise(body.replace("):Text", "):Integer"), False)
        self.exercise(body.replace("x:list[Text]", "x:list[Integer]"), False)
        self.exercise(body.replace("encode($)", "encode()"), False)

    def test_union(self):
        body = ('record Item {x:Integer} type Json=Text|Integer '
                'requires pure function f(xs:list[Item]|Json):Text '
                'record R {xs:optional[list[Item]|Json] derived d=f(present(xs)?xs:[])}')
        self.exercise(body, graph=False)
        self.exercise(body.replace("xs:list[Item]|Json", "xs:Json"), False)
        self.exercise(body.replace("xs:[]", 'xs:""'), False)

    def test_query(self):
        body = ("record Item {id:Integer x:Text} resource Rows of Item {identity(id) supplied} "
                "query q(k:Integer) {from Rows as r where r.id==k show r} "
                "requires pure function f(xs:list[Item]):Text "
                "record R {i:Integer derived d=f(q(i))}")
        self.exercise(body, graph=False)
        for old, new in (("q(i)", "q()"), ("q(i)", 'q("")'), ("list[Item]", "list[R]"),
                         ("show r", "show r.x"), ("r.id==k", "r.x==k")):
            self.exercise(body.replace(old, new), False)
        named = body.replace("list[Item]", "list[{v:Text}]").replace("show r", "show v=r.x")
        self.exercise(named, graph=False)
        for old, new in (("v:Text", "v:Integer"), ("v:Text", "v:Missing"), ("v=r", "w=r"),
                         ("v:Text", "v:Text v:Text"), ("v=r.x", "v=r.id"), ("v=r.x", "v=r.x,w=r.id")):
            self.exercise(named.replace(old, new), False)

    def test_closed_numeric_proof(self):
        body = ("enum E {a} type U=ExactNumber|E intent Price:U requires $==E.a or ($<10) "
                "requires pure function f(v:U):Float64 "
                "record R {x:optional[Price] derived d=f(present(x)?x:0)}")
        self.exercise(body, graph=False)
        self.exercise(body.replace("x:0", "x:10"), False)
        self.exercise(body.replace("v:U", "v:Float64"), False)

    def test_pending(self):
        prefix = "record R[type T] {x:T derived d=present(x)?x:"
        for arm, good in [('""', True), ("missing", False), ('1+"x"', False)]:
            doc = snapshots({"a": parse_document("world W {" + prefix + arm + "}}", "a")})
            report = doc.check()
            self.assertEqual(report["passed"], good, report["diagnostics"])
            if good:
                self.assertFalse(report["complete"])
                self.assertTrue(report["dependent_obligations"])

    def test_other_contexts(self):
        self.exercise("intent I:Text requires present($)", graph=True)
        self.exercise("predicate p(x:Text)=present(x)", graph=True)
        self.exercise("record R {x:Text rule:present(x)}")
        self.exercise("record R {x:Float64 derived d=x==0}", graph=False)
        self.exercise("record R {x:Integer derived d=x in {1}}", False)
        body = "requires pure function f(x:Integer):Integer record R {x:Integer derived d=f(x) derived b=d}"
        self.exercise(body, graph=False)
        self.exercise(body.replace("f(x) derived b=d", "f(x+1)"), graph=True)
