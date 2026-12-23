"""Audit GARNS Python runtime files in a checkout or wheel, without importing them.

Default exit status is nonzero for any old implementation or visible import.
Use --consumers-only during migration to check edges from retained modules.
Literal dynamic imports are included. The installed subprocess tests cover
computed imports that static inspection cannot prove absent.
"""
import argparse
import ast
from importlib.util import resolve_name
from pathlib import Path, PurePosixPath
import sys
from zipfile import ZipFile

RETIRED = ("garns.frontend", "garns.values", "garns.resolved_graph.adapter", "lark")


def retired(name):
    return any(name == root or name.startswith(root + ".") for root in RETIRED)


def imports(source, path):
    tree = ast.parse(source, filename=str(path))
    package = ".".join(path.parent.parts)
    builtin = {"__import__", "builtins.__import__"}
    module = {"importlib.import_module"}
    for node in ast.walk(tree):
        if isinstance(node, ast.Import):
            for item in node.names:
                yield node.lineno, item.name
                if item.asname and item.name in ("importlib", "builtins"):
                    if item.name == "importlib":
                        module.add(item.asname + ".import_module")
                    else:
                        builtin.add(item.asname + ".__import__")
        elif isinstance(node, ast.ImportFrom):
            base = "." * node.level + (node.module or "")
            if node.level:
                base = resolve_name(base, package)
            if retired(base):
                yield node.lineno, base
            else:
                for item in node.names:
                    name = base + "." + item.name
                    yield node.lineno, name
                    for loaders in builtin, module:
                        if name in loaders:
                            loaders.add(item.asname or item.name)
    for call in ast.walk(tree):
        if not isinstance(call, ast.Call):
            continue
        loader = ast.unparse(call.func)
        if loader not in builtin and loader not in module:
            continue
        args = {k.arg: k.value for k in call.keywords}
        name = call.args[0] if call.args else args.get("name")
        if not isinstance(name, ast.Constant) or not isinstance(name.value, str):
            continue
        value = name.value
        if loader in module:
            if value.startswith("."):
                context = call.args[1] if len(call.args) > 1 else args.get("package")
                owner = context.value if isinstance(context, ast.Constant) else package
                value = resolve_name(value, owner)
            yield call.lineno, value
            continue
        level = call.args[4] if len(call.args) > 4 else args.get("level")
        if isinstance(level, ast.Constant) and isinstance(level.value, int) and level.value:
            if not 0 < level.value <= len(package.split(".")):
                raise ValueError(f"{path}:{call.lineno}: invalid relative import level")
            value = resolve_name("." * level.value + value, package)
        yield call.lineno, value
        children = call.args[3] if len(call.args) > 3 else args.get("fromlist")
        if not retired(value) and isinstance(children, (ast.List, ast.Tuple, ast.Set)):
            for child in children.elts:
                if isinstance(child, ast.Constant) and isinstance(child.value, str):
                    yield call.lineno, value + "." + child.value


def files(root):
    if root.is_dir():
        for path in sorted((root / "garns").rglob("*.py")):
            yield PurePosixPath(path.relative_to(root)), path.read_bytes()
    else:
        with ZipFile(root) as wheel:
            for entry in wheel.infolist():
                path = PurePosixPath(entry.filename)
                if path.parts and path.parts[0] == "garns" and path.suffix == ".py":
                    yield path, wheel.read(entry)


def findings(root, consumers_only=False):
    package = False
    for path, source in files(root):
        package |= path == PurePosixPath("garns/__init__.py")
        module = ".".join(path.with_suffix("").parts)
        if retired(module):
            if not consumers_only:
                yield f"{path}: retired implementation"
            continue
        for line, name in imports(source, path):
            if retired(name):
                yield f"{path}:{line}: import of {name}"
    if not package:
        yield "missing garns/__init__.py"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("artifacts", type=Path, nargs="+", help="member root or wheel")
    parser.add_argument("--consumers-only", action="store_true",
                        help="check retained runtime callers only, without certifying removal")
    args = parser.parse_args()
    failed = False
    for path in args.artifacts:
        for issue in findings(path, args.consumers_only):
            print(f"{path}: {issue}", file=sys.stderr)
            failed = True
    return int(failed)


if __name__ == "__main__":
    raise SystemExit(main())
