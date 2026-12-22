"""Carrier direction, stored requirements and exact record comparisons."""
import unittest

from garns import parse_document
from garns._snapshot import snapshots
from garns.resolved_graph import from_graph_json


class CarrierRules(unittest.TestCase):
    def both(self, body, code=None):
        source = "world W {" + body + "} create W as w build mainBuild {world w}"
        docs = snapshots({"a": parse_document(source, "a")})
        for report in docs.check(), docs.analyze("a"), docs.analyze("a"), docs.check():
            errors = [d["code"] for d in report["diagnostics"]]
            if code:
                self.assertIn(code, errors, (body, errors))
            else:
                self.assertFalse(errors, (body, errors))
                self.assertTrue(report["complete"], body)
        return docs

    def test_boundaries(self):
        high = 10**45
        prefix = f"intent A:Integer requires $>=-2 intent B:A requires $!=0 and $<={high} type Alias=B "
        for ty in ("B", "Alias", "optional[Alias]"):
            for value in (-3, -2, 0, 1, high, high + 1):
                error = None if -2 <= value <= high and value else "E_CONSTRAINT"
                self.both(prefix + f"record R {{x:{ty} default {value}}}", error)
        self.both("intent A:Integer requires 0<=$ record R {x:A default -1}", "E_CONSTRAINT")
        self.both("intent A:Integer requires $<0 or $>1 record R {x:A default 3}")

    def test_dynamic(self):
        prefix = "requires pure function f(v:Integer):Boolean intent A:Integer requires f($) intent B:A "
        self.both(prefix + "record R {x:B default 3}", "E_CONSTRAINT")
        self.both(prefix + "record R {x:A default 3}")

    def test_validation(self):
        prefix = ("intent A:Text intent B:A intent D:Text format F:Text {} intent Wrapped:F "
                  "requires pure function test(x:%s):Boolean intent X:%s requires test($)")
        for actual, expected in (("A", "Text"), ("B", "Text"), ("A", "A")):
            self.both(prefix % (expected, actual))
        for actual, expected in (("Text", "A"), ("A", "D"), ("A", "Integer"),
                                 ("optional[A]", "Text"), ("F", "Text"), ("Wrapped", "Text")):
            self.both(prefix % (expected, actual), "E_ARGUMENT_KIND")

    def test_query(self):
        prefix = ("intent A:Integer intent B:Integer record R {id:Integer x:A} "
                  "resource Rows of R {identity(id) supplied} query q(p:%s) {from Rows as r where %s show r}")
        for condition in ("r.x==p", "p!=r.x"):
            docs = self.both(prefix % ("Integer", condition))
            wire = docs.checked_graph("a").to_json()
            self.assertEqual(from_graph_json(wire).to_json(), wire)
            for ty in ("B", "Text", "optional[Integer]"):
                self.both(prefix % (ty, condition), "E_TYPE")

    def test_record(self):
        self.both("record R {x:optional ExactNumber rule {x==null or (x>=8)}}")
        self.both("record R {x:ExactNumber rule {-100000000000000000000<x and x<=20}}")
        # expressionrulings supersedes the earlier literal rejection.
        self.both("record R {x:Float64 rule {x>=8}}")
        for body in ("x:optional ExactNumber rule {x>=8}",
                     "x:optional ExactNumber y:optional ExactNumber rule {x==null or y>=8}",
                     "x:Float64 y:Integer rule {x>=y}",
                     "x:ExactNumber y:Integer rule {x>=y}",
                     "x:ExactNumber rule {x+1>=8}"):
            self.both("record R {" + body + "}", "E_COLLECTION_TYPE")

    def test_constrained_alias_is_not_a_scalar(self):
        self.both("intent A:Integer intent B:A type C=B requires $>2 record R{x:C default 1}", "E_CONSTRAINT")
        self.both("intent A:Text type C=Text requires length($)<2 "
                  "requires pure function f(x:C):Boolean intent B:A requires f($)", "E_ARGUMENT_KIND")
        self.both("intent A:Integer type C=Integer requires $>2 record R {id:Integer x:A} "
                  "resource Rows of R {identity(id) supplied} query q(p:C){from Rows as r where r.x==p show r}",
                  "E_TYPE")

    def test_bound_carrier(self):
        template = "module M[type T] {intent A:T intent B:A record R {x:B default 1}} create M[%s] as m"
        for ty in ("Integer", "Text"):
            source = "world W {" + template % ty + "} create W as w build mainBuild {world w}"
            docs = snapshots({"a": parse_document(source, "a")})
            self.assertTrue(docs.check()["dependent_obligations"])
            selected = docs.analyze("a")
            self.assertEqual([e["code"] for e in selected["diagnostics"]],
                             [] if ty == "Integer" else ["E_CONSTRAINT"])
            self.assertFalse(selected["dependent_obligations"])

    def test_constrained_wrapper(self):
        for ty in ("C", "optional[C]", "Alias"):
            prefix = "intent I:Integer requires $>0 type C=I requires $<5 type Alias=C "
            for value in (-1, 5):
                self.both(prefix + f"record R {{x:{ty} default {value}}}", "E_CONSTRAINT")
            self.both(prefix + f"record R {{x:{ty} default 2}}")

    def test_alias_optional(self):
        prefix = "intent I:Integer requires $>0 type O=optional[I] type Nested=optional[O] "
        for ty in ("O", "Nested"):
            for value in ("2", "-2", "null"):
                self.both(prefix + f"record R {{x:{ty} default {value}}}",
                          "E_CONSTRAINT" if value == "-2" else None)

    def test_repeated_generic(self):
        prefix = "intent I[type T]:T "
        uses = (("record R {x:%s default 1}", "E_CONSTRAINT"),
                ("requires pure function f(x:Integer):Boolean intent X:%s requires f($)", "E_ARGUMENT_KIND"),
                ("record R {id:Integer x:%s} resource Rows of R {identity(id) supplied} "
                 "query q(p:Integer){from Rows as r where r.x==p show r}", "E_TYPE"))
        for body, code in uses:
            self.both(prefix + body % "I[I[Integer]]")
            self.both(prefix + body % "I[I[Text]]", code)
