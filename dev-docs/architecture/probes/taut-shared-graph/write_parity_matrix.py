"""Generated difference matrix from inert Gyld rows plus executed small examples."""
import ast
import json
from pathlib import Path
from parity_access import example, raw

here = Path(__file__).parent
rows = []
qualifications = {}
for cls in ast.parse((here / "parity.gyld.py").read_text()).body:
    if not isinstance(cls, ast.ClassDef):
        continue
    row = {node.targets[0].id: node.value.value for node in cls.body
           if isinstance(node, ast.Assign) and isinstance(node.targets[0], ast.Name)
           and isinstance(node.value, ast.Constant)}
    if "topic" in row:
        rows.append({"record": cls.name, **row})
    elif row:
        qualifications[cls.name] = row
p, n = example()
examples = {
    "packet.child.label": {"generated_python": p.child.label, "rust_python": n.child.label},
    "packet.values[1]": {"generated_python": p.values[1], "rust_python": n.values[1]},
    "packet.labels['a']": {"generated_python": p.labels["a"], "rust_python": n.labels["a"]},
    "packet.maybe": {"generated_python": p.maybe, "rust_python": n.maybe},
    "packet.choice is Choice.count": {"generated_python": p.choice is raw.Choice.count, "rust_python": n.choice is raw.Choice.count},
    "packet.count": {"generated_python": p.count, "rust_python": n.count},
    "packet.boolean": {"generated_python": p.boolean, "rust_python": n.boolean},
    "type(packet.values).__name__": {"generated_python": type(p.values).__name__, "rust_python": type(n.values).__name__},
    "packet.child is packet.child": {"generated_python": p.child is p.child, "rust_python": n.child is n.child},
    "packet.child == packet.child": {"generated_python": p.child == p.child, "rust_python": n.child == n.child},
    "list(packet.labels.keys())": {"generated_python": list(p.labels.keys()), "rust_python": list(n.labels.keys())},
}
(here / "parity-matrix.json").write_text(json.dumps({
    "source": "parity.gyld.py; generated view, not a separate authored assessment",
    "rows": rows, "executed_examples": examples, "qualifications": qualifications,
}, indent=2) + "\n")
print("Generated parity-matrix.json:", len(rows), "rows and", len(examples), "executed examples")
