"""Direct generated-field audit: intentional wrapper differences stay observable."""
from dataclasses import fields
import inspect
import json
import unittest
from parity_access import EXAMPLE, example, python_packet, raw, rust_packet
from access import native_module


class DirectFields(unittest.TestCase):
    def test_names_and_nested_attribute_access(self):
        p, n = example()
        names = [f.name for f in fields(p)]
        self.assertEqual(names, ["child", "maybe", "values", "labels", "choice", "text", "count", "boolean"])
        self.assertTrue(all(hasattr(n, name) for name in names))
        self.assertEqual(p.child.label, n.child.label)
        self.assertEqual(n.child.payload_address(), n.payload_address())

    def test_optional_null_and_omission(self):
        for omitted in (False, True):
            data = dict(EXAMPLE)
            if omitted:
                del data["maybe"]
            p, n = python_packet(json.dumps(data)), rust_packet(json.dumps(data))
            self.assertIsNone(p.maybe)
            self.assertIsNone(n.maybe)

    def test_constructor_and_default_differences(self):
        with self.assertRaises(TypeError):
            raw.Packet()
        with self.assertRaises(TypeError):
            native_module().Packet()
        n = native_module().Packet.rust_default()
        self.assertEqual(n.child.label, "")
        self.assertEqual(len(n.values), 0)
        self.assertEqual(n.choice, raw.Choice.empty)
        self.assertIn("text: 'str | None' = None", str(inspect.signature(raw.Packet)))

    def test_lists_have_matching_element_reads(self):
        p, n = example()
        self.assertEqual(len(p.values), len(n.values))
        self.assertEqual(list(n.values), p.values)
        self.assertEqual(n.values[-1], p.values[-1])
        with self.assertRaises(IndexError):
            n.values[100]

    def test_list_python_type_mutation_slice_and_equality_differ(self):
        p, n = example()
        self.assertIsInstance(p.values, list)
        self.assertNotIsInstance(n.values, list)
        self.assertNotEqual(p.values, n.values)
        self.assertEqual(p.values[:1], [0])
        with self.assertRaises(TypeError):
            n.values[:1]
        with self.assertRaises(AttributeError):
            n.values.append(1)

    def test_map_matching_key_access_but_type_and_order_differ(self):
        p, n = example()
        self.assertEqual(p.labels["a"], n.labels["a"])
        self.assertEqual(len(p.labels), len(n.labels))
        self.assertIsInstance(p.labels, dict)
        self.assertNotIsInstance(n.labels, dict)
        self.assertEqual(list(p.labels), ["z", "a"])
        self.assertEqual(n.labels.keys(), ["a", "z"])
        with self.assertRaises(KeyError):
            n.labels["missing"]
        with self.assertRaises(AttributeError):
            n.labels.items()

    def test_enum_exact_class_is_explicit_adapter(self):
        p, n = example()
        self.assertIs(p.choice, raw.Choice.count)
        self.assertIs(n.choice, raw.Choice.count)
        self.assertEqual(n.choice.name, "count")
        self.assertEqual(n.choice.value, 2)

    def test_oneof_fields_are_fields_not_a_union_api(self):
        p, n = example()
        self.assertEqual(p.count, n.count)
        self.assertEqual(n.count, 0)
        self.assertIsNone(n.text)
        data = dict(EXAMPLE, text="also present")
        self.assertEqual(python_packet(json.dumps(data)).text, "also present")
        self.assertEqual(rust_packet(json.dumps(data)).text, "also present")

    def test_i64_precision_and_limit_difference(self):
        p, n = example()
        self.assertEqual(p.values[1], 9007199254740993)
        self.assertEqual(n.values[1], 9007199254740993)
        self.assertEqual(n.values[-1], 2**63 - 1)
        data = dict(EXAMPLE, values=[str(2**70)])
        self.assertEqual(python_packet(json.dumps(data)).values[0], 2**70)
        with self.assertRaises(Exception):
            rust_packet(json.dumps(data))

    def test_identity_and_equality_are_not_automatic_parity(self):
        p, n = example()
        self.assertIs(p.child, p.child)
        self.assertIsNot(n.child, n.child)
        self.assertEqual(p.child, raw.Child("nested"))
        self.assertNotEqual(n.child, n.child)
        self.assertEqual(n.child.payload_address(), n.child.payload_address())

    def test_mutation_difference_is_intentional(self):
        p, n = example()
        p.child.label = "changed"
        self.assertEqual(p.child.label, "changed")
        with self.assertRaises(AttributeError):
            n.child.label = "changed"
        with self.assertRaises(TypeError):
            n.labels["a"] = 2

    def test_serialization_methods_are_not_generated_parity(self):
        p, n = example()
        self.assertFalse(hasattr(p, "to_json"))
        self.assertFalse(hasattr(p, "to_cbor"))
        self.assertFalse(hasattr(n, "to_json"))
        self.assertTrue(hasattr(n, "to_cbor"))
        self.assertTrue(bytes(n.to_cbor()))

    def test_missing_required_and_discriminator_differ(self):
        data = dict(EXAMPLE)
        del data["boolean"]
        self.assertIsNone(python_packet(json.dumps(data)).boolean)
        with self.assertRaises(Exception):
            rust_packet(json.dumps(data))
        del data["choice"]
        for load in (python_packet, rust_packet):
            with self.assertRaises(Exception):
                load(json.dumps(data))


if __name__ == "__main__":
    unittest.main(verbosity=2)
