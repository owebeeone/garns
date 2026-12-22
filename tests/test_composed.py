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

    def pending_check(self, body, good=True):
        doc = snapshots({"a": parse_document("world W {" + body + "}", "a")})
        for report in doc.check(), doc.check():
            self.assertEqual(report["passed"], good, (body, report["diagnostics"]))
            if good:
                self.assertFalse(report["complete"])
                self.assertTrue(report["dependent_obligations"])

    def test_pending_alias_guard(self):
        for ty in ("I[I[list[T]]]", "optional[I[I[list[T]]]]"):
            prefix = f"type I[type A]=A record R[type T] {{x:{ty} derived d=present(x)?x:"
            self.pending_check(prefix + "1}", False)
            self.pending_check(prefix + "[]}")
        self.pending_check("type I[type A]=A record R[type T] {x:I[I[T]] derived d=present(x)?x:1}")
        for target in ("I[A]", "I[list[A]]"):
            body = f"type I[type A]={target} record R[type T] {{x:I[T] derived d=present(x)?x:1}}"
            doc = snapshots({"a": parse_document("world W {" + body + "}", "a")})
            for report in doc.check(False, 16), doc.check(False, 16):
                self.assertFalse(report["complete"])

    def test_pending_shape(self):
        aliases = "type L[type A]=list[A] type M[type A]=L[A] type I[type A]=A "
        for ty in ("L[T]", "M[T]", "optional[L[T]]", "optional[I[M[T]]]", "I[list[T]]"):
            prefix = aliases + f"record R[type T] {{x:{ty} derived d=present(x)?x:"
            self.pending_check(prefix + "1}", False)
            self.pending_check(prefix + "[]}")
        self.pending_check(aliases + "record R[type T] {x:I[T] derived d=present(x)?x:1}")
        for ty in ("list[T]", "optional[list[T]]"):
            prefix = f"record R[type T] {{x:{ty} derived d=present(x)?"
            self.pending_check(prefix + "x:1}", False)
            self.pending_check(prefix + "1:x}", False)
            self.pending_check(prefix + "x:[]}")
            self.pending_check(prefix.replace(" d=", " d:list[Integer]=") + "x:[]}")
        self.pending_check("record R[type T] {x:optional[T] derived d=present(x)?x:1}")
        self.pending_check("record R[type T] {x:Text derived d:optional[T]=x}")
        self.pending_check("record R[type T] {x:Text derived d:optional[list[T]]=x}", False)
        self.pending_check("record R[type T] {x:optional[set[T]] derived d=present(x)?x:[]}", False)

    def test_pending_number(self):
        for arms in ("x:1", "1:x"):
            for decl in ("d:Float64=present(x)?" + arms,
                         "d=present(x)?" + arms + " derived c:Float64=d"):
                body = "record R[type T] {x:T derived " + decl + "}"
                self.pending_check(body)
                for ty in ("Text", "Integer", "Float64"):
                    source = "world W {" + body + " record C {v:R[" + ty + "]}} create W as w build mainBuild {world w}"
                    docs = snapshots({"a": parse_document(source, "a")})
                    for result in docs.check(), docs.analyze("a"), docs.analyze("a"), docs.check():
                        self.assertEqual(result["passed"], ty == "Float64", (source, result["diagnostics"]))
                self.pending_check(body.replace("Float64", "Text"), False)
                self.pending_check(body.replace("1", "9007199254740993"), False)
                self.pending_check(body.replace("1", "missing"), False)

    def test_call_admission(self):
        body = "requires pure function f(x:Integer):Integer record R {x:Integer derived d=f(%s)}"
        self.exercise(body % "1/0", False)
        self.exercise(body % "1+1", graph=True)
        self.exercise(body % "x+1", graph=True)
        pair = "requires pure function f(i:Integer,j:Integer):Integer record R {x:Integer derived d=f(%s)}"
        for args in ("1/0,x+1", "x+1,1/0"):
            self.exercise(pair % args, False)
            self.exercise(pair % args.replace("1/0", "1+1"), graph=True)

    def test_pending_sum(self):
        for arms in ("x:1", "1:x"):
            for expr in ("d+z", "z+d", "d+d"):
                body = (f"record R[type T] {{x:T z:Float64 derived d=present(x)?{arms} "
                        f"derived c:Float64={expr}}}")
                self.pending_check(body)
                for ty in ("Text", "Integer", "Float64"):
                    src = "world W {" + body + " record C {v:R[" + ty + "]}} create W as w build mainBuild {world w}"
                    docs = snapshots({"a": parse_document(src, "a")})
                    for result in docs.check(), docs.analyze("a"), docs.check():
                        self.assertEqual(result["passed"], ty == "Float64", (src, result["diagnostics"]))
