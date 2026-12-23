"""Typed expression checks against independent synthetic controls."""
import unittest

from garns import parse_document
from garns._snapshot import snapshots
from garns.resolved_graph import from_graph_json


class ExpressionRules(unittest.TestCase):
    def both(self, body, good=True):
        src = "world W {" + body + "} create W as w build mainBuild {world w}"
        docs = snapshots({"a": parse_document(src, "a")})
        for result in docs.check(), docs.analyze("a"), docs.analyze("a"), docs.check():
            self.assertEqual(result["exit_code"], int(not good), (body, result["diagnostics"]))
            self.assertEqual(bool(result["diagnostics"]), not good)
            if good:
                self.assertTrue(result["complete"], body)
        return docs

    def test_float(self):
        for lit in ("0", "-1.0", "0.5", "9007199254740992", "1e2"):
            self.both(f"intent V:Float64 requires $>={lit} and {lit}<=$")
        for lit in ("9007199254740993", "9007199254740993.0", "1e999", "1e-999"):
            self.both(f"intent V:Float64 requires $>={lit}", False)
        self.both("record R {x:Float64 n:Integer rule:x>=n}", False)
        self.both("record R {x:Integer rule:x>=0.5}", False)
        docs = self.both("intent V:Float64 requires $>=0.0 and $<=1.0")
        wire = docs.checked_graph("a").to_json()
        self.assertEqual(from_graph_json(wire).to_json(), wire)

    def test_exact(self):
        self.both("record R {x:ExactNumber rule:(x*1000000000000000000000000000000)%1==0}")
        self.both("record R {x:ExactNumber n:Integer rule:(n*x)%1==0}")
        self.both("record R {x:ExactNumber n:Float64 rule:(n*x)%1==0}", False)
        self.both("intent V:ExactNumber requires $%0.01==0")

    def test_special(self):
        prefix = "enum E {a} type U=ExactNumber|E intent V:U requires "
        self.both(prefix + "$==E.a or ($>0 and $%0.01==0)")
        for test in ("$>0", "$==E.a and $>0", "$==E.a or ($>0 and $%0.01==0) or $>0"):
            self.both(prefix + test, False)
        self.both(prefix.replace("{a}", "{a,b}") + "$==E.a or $>0", False)
        self.both("enum F {a} " + prefix + "$==F.a or $>0", False)
        self.both(prefix.replace("ExactNumber", "Text") + "$==E.a or $>0", False)

    def test_every(self):
        body = "record R {xs:list[Integer] rule {every n in xs {n>=0; n<=9}}}"
        self.both(body)
        self.both(body.replace("n>=0", "n"), False)
        self.both(body.replace("list[Integer]", "Integer"), False)
        self.both(body.replace("n<=9", "missing<=9"), False)
        self.both(body.replace("xs:list", "n:Integer xs:list"), False)

    def test_calls(self):
        body = ('requires pure function valid(x:Text, pattern:Text):Boolean '
                'record R {x:Text rule:valid(x,"a")}')
        report = self.both(body).analyze("a")
        self.assertEqual([e["origin"]["name"] for e in report["reference_edges"]], ["R"])
        self.both(body.replace('x,"a"', 'x'), False)
        self.both(body.replace('x,"a"', 'x,1'), False)
        self.both(body.replace(':Boolean', ':Text'), False)
        self.both(body.replace('valid(x,"a")', 'valid(x,x++"a")'))
        self.both(body.replace('valid(x,"a")', 'valid(x,x++1)'), False)
        self.both('record R {x:optional[Text] rule:x==null or matches(x,"a")}')
        self.both('record R {x:optional[Text] rule:matches(x,"a")}', False)

    def test_queries(self):
        prefix = ("record R {id:Integer x:optional[E]} resource Rows of R {identity(id) supplied} "
                  "query q(){from Rows as r where r.x==E.a show r}")
        self.both("enum E {a,b} " + prefix)
        self.both("enum E {a,b} " + prefix.replace("E.a", "E.c"), False)
        self.both("enum E {a,b} enum F {a} " + prefix.replace("E.a", "F.a"), False)
        context = "requires context actor:Text " + prefix.replace("optional[E]", "Text").replace("E.a", "actor")
        docs = self.both(context)
        from garns.resolved_graph import Callable, NameExpression

        live = docs.checked_graph("a")
        for graph in (live, from_graph_json(live.to_json())):
            world, = graph.worlds()
            actor = world.find(("actor",))
            self.assertNotIsInstance(actor, Callable)
            self.assertEqual(actor.declared_type.name, "Text")
            todo = [world.find(("q",)).body]
            reads = []
            while todo:
                expr = todo.pop()
                todo.extend(expr.children)
                if (isinstance(expr, NameExpression)
                        and expr.referenced_declaration.identity == actor.identity):
                    reads.append(expr.result_type.identity)
            self.assertEqual(reads, [actor.declared_type.identity])
        self.both(context.replace("actor:Text", "actor:Integer"), False)
        self.both(context.replace("q()", "q(actor:Integer)"), False)
        self.both(context.replace("requires context actor:Text", ""), False)

    def test_key_projection(self):
        body = ("record P {id:Integer other:Integer} resource Ps of P {identity(id) supplied} "
                "record R {p:identity[Ps] rule {p.id in {20,30}}} query q(){from Ps as p show p}")
        self.both(body)
        self.both(body.replace("p.id", "p.other"), False)
        self.both(body.replace("p.id", "p"), False)
        self.both(body.replace("identity[Ps]", "optional[identity[Ps]]"), False)

    def test_key_nominal(self):
        body = ("intent X:Integer intent Y:Integer record P {id:X} "
                "resource Ps of P {identity(id) supplied} "
                "record R {p:identity[Ps] y:X rule:%s} query q(){from Ps as p show p}")
        for expr in ("p.id==y", "y!=p.id", "p.id in {y}", "y in {p.id}"):
            self.both(body % expr)
            self.both((body % expr).replace("y:X", "y:Y"), False)

    def test_host_nominal(self):
        body = ("intent X:Text requires length($)>0 intent Y:Text "
                "requires pure function f(x:X):Boolean record R {x:X rule:f(x)}")
        self.both(body)
        self.both(body.replace("x:X rule:f", "x:optional[X] rule:x==null or f"))
        for ty in ("Y", "Text", "optional[X]"):
            self.both(body.replace("x:X rule", "x:" + ty + " rule"), False)
        self.both(body.replace("x:X rule:f", "x:optional[Y] rule:x==null or f"), False)
        self.both(body.replace("x:X rule:f(x)", "x:list[X] rule {every v in x {f(v)}}"))

    def test_step_spellings(self):
        for lit in ("0", "0.00", "0e0", "-0.1"):
            self.both("record R {x:ExactNumber rule:x%0.01==" + lit + "}")
        self.both("record R {x:Integer rule:x%1==0.00}", False)
        self.both("record R {x:ExactNumber y:Float64 rule:x%0.01==y}", False)

    def test_runtime_addition(self):
        prefix = "requires pure function valid(x:Text, pattern:Text):Boolean "
        prefix += "record R {x:Text n:Integer rule:valid(x, ("
        for expr in ('x + "a"', '"a" + x + "b"', 'x ++ "a"', 'x + (x ++ "b")'):
            docs = self.both(prefix + expr + "))}")
            wire = docs.checked_graph("a").to_json()
            self.assertEqual(from_graph_json(wire).to_json(), wire)
        for expr in ('x + n', 'n + x', 'x - x', 'x + x - x', 'x - x + x', 'true + x'):
            self.both(prefix + expr + "))}", False)
        self.both("record R {n:Integer rule:n + 1 == 2}")
        self.both("record R {n:Integer rule:n ++ 1 == 2}", False)
