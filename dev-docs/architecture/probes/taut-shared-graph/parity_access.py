"""Explicit hydration and direct field exposure, not automatically generated APIs."""
import importlib.util
import json
import sys
from pathlib import Path
from access import native_module
from taut.wire import jsoncodec

HERE = Path(__file__).parent
spec = importlib.util.spec_from_file_location("parity_api", HERE / "parity-generated/python/api.py")
raw = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = raw
spec.loader.exec_module(raw)

EXAMPLE = {
    "child": {"label": "nested"}, "maybe": None,
    "values": ["0", "9007199254740993", "9223372036854775807"],
    "labels": {"z": "0", "a": "1"}, "choice": "count",
    "text": None, "count": "0", "boolean": False,
}


def python_packet(text):
    data = jsoncodec.from_json(raw.SCHEMA, "Packet", text)
    data["child"] = raw.Child(**data["child"])
    data["choice"] = raw.Choice[data["choice"]]
    return raw.Packet(**data)


def rust_packet(text):
    wire = jsoncodec.json_to_cbor(raw.SCHEMA, "Packet", text)
    return native_module().Packet.from_cbor(wire)


def example():
    text = json.dumps(EXAMPLE)
    return python_packet(text), rust_packet(text)
