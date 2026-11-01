"""Hand-authored structural witness expectations; no native/reference fixtures."""
import re
import unittest

from tools import template_historical_shapes as shapes


FILE = "<virtual>/shapes.garns"


def atom(name):
    return [f"<builtin>:0:builtin_type:{name}", [], False, [], [], None]


def applied(name, value):
    return [f"<builtin>:0:builtin_type:{name}", [], False,
            [["<builtin>:0:parameter:T0", value]], [value], None]


def inspect(source, target):
    start = source.index(target, source.index("create ") + len("create "))
    return shapes.inspect(source, FILE, ["type_ref", start, start + len(target)])


def parameter(source, phrase):
    return f"{FILE}:{source.index(phrase)}:parameter:{phrase.split()[1]}"


def cause(path, facet):
    return {"path": path, "facet": facet}


class HistoricalShapesTests(unittest.TestCase):
    def test_literal_identity_and_witness_come_from_original_source(self):
        source = "module F[type T]; specialize module F[Text] {} create F[Text] as x"
        result = inspect(source, "F[Text]")
        root = [["root", f"{FILE}:9:parameter:T"]]
        self.assertEqual([atom("Text")], result["arguments"])
        self.assertEqual(f"{FILE}:0:module:F", result["primary"])
        candidate = result["candidates"][0]
        self.assertEqual(f"{FILE}:18:module:F", candidate["uid"])
        self.assertEqual([cause(root, "value")], candidate["matching_causes"])
        self.assertTrue(candidate["matched"])
        self.assertIsNone(candidate["reason"])
        self.assertEqual([], candidate["captures"])

    def test_registration_order_and_structured_captures(self):
        source = "module F[type A]; specialize[type V] module F[list[V]] {} specialize module F[list[Text]] {} create F[list[Text]] as x"
        result = inspect(source, "F[list[Text]]")
        root = [["root", parameter(source, "type A")]]
        partial, full = result["candidates"]
        self.assertEqual([0, 1], [r["record_ordinal"] for r in result["candidates"]])
        self.assertEqual([applied("list", atom("Text"))], result["arguments"])
        self.assertEqual([{"formal": parameter(source, "type V"), "path": root + [["argument", 0]], "value": atom("Text")}], partial["captures"])
        self.assertCountEqual([cause(root + [["family"]], "value"), cause(root + [["argument", 0]], "kind")], partial["matching_causes"])
        self.assertCountEqual([cause(root + [["family"]], "value"), cause(root + [["argument", 0]], "value")], full["matching_causes"])
        self.assertTrue(partial["matched"] and full["matched"])

    def test_reverse_registration_is_not_sorted_by_pattern_or_winner(self):
        source = "module F[type A]; specialize module F[list[Text]] {} specialize[type V] module F[list[V]] {} create F[list[Text]] as x"
        rows = inspect(source, "F[list[Text]]")["candidates"]
        self.assertEqual([], rows[0]["formals"])
        self.assertEqual("V", rows[1]["formals"][0]["name"])

    def test_repeated_capture_keeps_first_path_and_reads_both_values(self):
        source = "module F[type A,type B]; specialize[type V] module F[list[V],V] {public type Result=V} create F[list[Text],Text] as x"
        row = inspect(source, "F[list[Text],Text]")["candidates"][0]
        a = [["root", parameter(source, "type A")]]
        b = [["root", parameter(source, "type B")]]
        self.assertEqual([{"formal": parameter(source, "type V"), "path": a + [["argument", 0]], "value": atom("Text")}], row["captures"])
        self.assertCountEqual([cause(a + [["family"]], "value"), cause(a + [["argument", 0]], "kind"),
                               cause(a + [["argument", 0]], "value"), cause(b, "value")], row["matching_causes"])
        self.assertNotIn(cause(b, "kind"), row["matching_causes"])

    def test_repeated_capture_failure_discards_earlier_successes_and_captures(self):
        source = "module F[type A,type B]; specialize[type V] module F[list[V],V] {} create F[list[Text],Integer] as x"
        row = inspect(source, "F[list[Text],Integer]")["candidates"][0]
        a = [["root", parameter(source, "type A")], ["argument", 0]]
        b = [["root", parameter(source, "type B")]]
        self.assertFalse(row["matched"])
        self.assertEqual("repeated-capture", row["reason"])
        self.assertEqual([], row["captures"])
        self.assertCountEqual([cause(a, "value"), cause(b, "value")], row["matching_causes"])

    def test_literal_failure_retains_only_the_rejecting_child(self):
        source = "module F[type A,type B]; specialize[type V] module F[V,list[Text]] {} create F[Integer,list[Boolean]] as x"
        row = inspect(source, "F[Integer,list[Boolean]]")["candidates"][0]
        b = [["root", parameter(source, "type B")], ["argument", 0]]
        self.assertEqual("value", row["reason"])
        self.assertEqual([], row["captures"])
        self.assertEqual([cause(b, "value")], row["matching_causes"])

    def test_constructor_mismatch_reads_family_and_atom_mismatch_reads_root(self):
        source = "module F[type A]; specialize[type V] module F[list[V]] {} create F[optional[Text]] as x"
        row = inspect(source, "F[optional[Text]]")["candidates"][0]
        root = [["root", parameter(source, "type A")]]
        self.assertEqual([cause(root + [["family"]], "value")], row["matching_causes"])
        source = source.replace("optional[Text]", "Text")
        row = inspect(source, "F[Text]")["candidates"][0]
        self.assertEqual([cause(root, "value")], row["matching_causes"])

    def test_nested_constructor_paths_and_default_identity(self):
        source = "module F[type A]; specialize[type V] module F[optional[list[V]]] {} create F[optional[list[Text]]] as x"
        row = inspect(source, "F[optional[list[Text]]]")["candidates"][0]
        root = [["root", parameter(source, "type A")]]
        self.assertEqual(root + [["argument", 0], ["argument", 0]], row["captures"][0]["path"])
        source = "module F[type A=Text]; specialize module F[Text] {} create F as x"
        result = inspect(source, "F")
        self.assertEqual([atom("Text")], result["arguments"])
        self.assertEqual(atom("Text"), result["formals"][0]["default"])

    def test_export_and_inert_aliases_preserve_source_offsets(self):
        source = " module F[type A] {public type Marker=A} specialize module F[Text] {type Marker=Integer;}; export create F[Text] as x "
        result = inspect(source, "F[Text]")
        self.assertEqual(f"{FILE}:1:module:F", result["primary"])
        self.assertEqual(f"{FILE}:{source.index('create')}:instance:x", result["creation"]["uid"])

    def test_target_anchor_is_strict_and_does_not_accept_boolean_offsets(self):
        source = "module F[type A]; specialize module F[Text] {} create F[Text] as x"
        target = inspect(source, "F[Text]")["creation"]["target_node"]
        for malformed in [["type_ref", target[1] + 1, target[2]], ["path", *target[1:]],
                          ["type_ref", False, target[2]], tuple(target), None]:
            with self.subTest(target=malformed), self.assertRaises(ValueError):
                shapes.inspect(source, FILE, malformed)

    def test_builtin_shadowing_is_rejected_at_every_declared_binding(self):
        # In particular, the authored Integer=Integer alias is a cycle rather
        # than a reference to the builtin; its first identifier must be refused.
        sources = [
            "module {name}[type A]; create {name}[Text] as x",
            "module F[type {name}]; create F[Text] as x",
            "module F[type A]; specialize[type {name}] module F[{name}] {{}} create F[Text] as x",
            "module F[type A] {{public type {name}={name}}} specialize module F[Text] {{}} create F[Text] as x",
            "module F[type A]; specialize module F[Text] {{public type {name}={name}}} create F[Text] as x",
        ]
        for name in sorted(shapes.BINDING_BUILTINS):
            for template in sources:
                source = template.format(name=name)
                target = re.search(r"\bcreate\s+(.+?)\s+as\s+\w+", source)
                with self.subTest(name=name, source=source), self.assertRaisesRegex(ValueError, "builtin shadowing"):
                    shapes.inspect(source, FILE, ["type_ref", target.start(1), target.end(1)])
        self.assertTrue({"identity", "set", "object", "Patch", "resource", "pack_length", "pack_element"}
                        <= shapes.BINDING_BUILTINS)

    def test_body_aliases_cannot_shadow_formals_or_change_another_rhs(self):
        sources = [
            "module F[type A] {public type A=A} create F[Text] as x",
            "module F[type A]; specialize[type V] module F[V] {public type V=V} create F[Text] as x",
            "module F[type A] {public type First=Text public type Second=First} create F[Text] as x",
            "module F[type A] {public type First=Second public type Second=Text} create F[Text] as x",
            "module F[type A] {public type Marker=A public type Marker=Text} create F[Text] as x",
            "module F[type A] {public type Marker=Text public type Text=Integer} create F[Text] as x",
        ]
        for source in sources:
            with self.subTest(source=source), self.assertRaises(ValueError):
                inspect(source, "F[Text]")

    def test_malformed_or_effectful_sources_are_not_silently_admitted(self):
        sources = [
            "module F[type A]; specialize[type V] module F[Text] {} create F[Text] as x",
            "module F[type A]; specialize module F[Text] requires evaluate(true) {} create F[Text] as x",
            "module F[type A] {create F[Text] as nested} create F[Text] as x",
            "module F[type A] {public type Marker=Missing} create F[Text] as x",
            "module F[type A] {private type Marker=Text} create F[Text] as x",
            "module F[type A] {public type Marker=list[A]} create F[Text] as x",
            "module F[type A] {public type A=A} create F[Text] as x",
            "module F[type A] {record R {id:A}} create F[Text] as x",
            "module F[type A]; create F[Text] as x create F[Text] as y",
            "module F[type A]; create F[Text] as x junk",
            "module F[type A];; create F[Text] as x",
            "module F[type A] {}; create F[Text] as x",
            "module F[type A]; create F[Text] as x;",
            "module F[type A]; export specialize module F[Text] {} create F[Text] as x",
            "module F[type A]; create F[Text,Integer] as x",
            "module F[type A]; create F as x",
            "module F[type A=Text,type B]; create F as x",
            "module F[type A:list[Text]]; create F[Text] as x",
            "module F[type A=list[Text]]; create F as x",
            "module F[type A,type A]; create F[Text,Text] as x",
            "module F[type Text]; create F[Text] as x",
            "module F[type A]; create F[set[Text]] as x",
            "module F[type A]; create F[list[Text,Integer]] as x",
            "module F[type A]; create F[list] as x",
            "module F[type A]; create F[Text] as x // comment",
            "module F[type A]; create F[Text] as x \N{GREEK SMALL LETTER ALPHA}",
        ]
        for source in sources:
            target = re.search(r"\bcreate\s+(.+?)\s+as\s+\w+", source)
            self.assertIsNotNone(target)
            with self.subTest(source=source), self.assertRaises(ValueError):
                shapes.inspect(source, FILE, ["type_ref", target.start(1), target.end(1)])

    def test_recursion_and_input_size_are_bounded(self):
        argument = "list[" * (shapes.MAX_DEPTH + 2) + "Text" + "]" * (shapes.MAX_DEPTH + 2)
        source = f"module F[type A]; create F[{argument}] as x"
        with self.assertRaisesRegex(ValueError, "nesting budget"):
            shapes.inspect(source, FILE, ["type_ref", 0, 0])
        with self.assertRaisesRegex(ValueError, "bounded ASCII"):
            shapes.inspect(" " * (shapes.MAX_SOURCE + 1), FILE, ["type_ref", 0, 0])


if __name__ == "__main__":
    unittest.main()
