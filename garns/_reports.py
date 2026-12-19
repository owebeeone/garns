"""Format native reports without changing Python's process-wide digit limit."""
from decimal import Decimal
import json


def dump_report(value, *, indent=None):
    try:
        return json.dumps(value, indent=indent)
    except ValueError:
        # A large integer may exceed the interpreter's int-to-string limit.
        # Decimal construction from int is exact even at default precision.
        return _exact_json(value)


def _exact_json(value):
    if type(value) is int:
        return format(Decimal(value), "f")
    if isinstance(value, dict):
        return "{" + ",".join(json.dumps(key) + ":" + _exact_json(item)
                              for key, item in value.items()) + "}"
    if isinstance(value, list):
        return "[" + ",".join(map(_exact_json, value)) + "]"
    return json.dumps(value)
