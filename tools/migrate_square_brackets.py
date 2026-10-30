"""Offline source migration; not part of runtime parsing.

Only explicit legacy applications and formal headers are converted. Quoted
GARNS strings/comments and comparisons are preserved. Python fixtures are
edited at string-expression boundaries, including interpolated fragments.
"""
import argparse
import ast
import copy
from pathlib import Path
import re

LEX = re.compile(r'"(?:[^"\\]|\\.)*"|//[^\n]*|::<|<=|>=|[A-Za-z_][A-Za-z0-9_]*|[^\s]', re.S)
KINDS = {'public', 'type', 'intent', 'target', 'policy', 'component', 'value',
         'record', 'role', 'projection', 'order', 'fields', 'assignments', 'module'}


def migrate_source(source):
    tokens = [token for token in LEX.finditer(source)
              if token.group() != '\0' and not token.group().startswith('//')]
    edits, angles, delimiters = [], [], []
    for index, token in enumerate(tokens):
        text = token.group()
        if text.startswith(('"', '//')):
            continue
        declaration = (index > 1 and tokens[index - 2].group() in {
            'module', 'world', 'build', 'deployment', 'type', 'intent', 'record',
            'trait', 'value', 'alias', 'concept', 'profile'})
        recipe = index > 2 and tokens[index - 3].group() == 'recipe'
        formal = text == '<' and (declaration or recipe or
            index > 0 and tokens[index - 1].group() == 'specialize' or
            index == 0 and index + 1 < len(tokens) and tokens[index + 1].group() in KINDS)
        if text == '::<' or formal:
            edits.append((token.start(), token.end(), '['))
            angles.append(tuple(delimiters))
        elif text == '>' and angles and angles[-1] == tuple(delimiters):
            edits.append((token.start(), token.end(), ']'))
            angles.pop()
        elif text in {'(', '[', '{'}:
            delimiters.append(text)
        elif text in {')', ']', '}'} and delimiters:
            delimiters.pop()
    for start, end, replacement in reversed(edits):
        source = source[:start] + replacement + source[end:]
    return source


def migrate_python(source):
    tree = ast.parse(source)
    parents = {child: parent for parent in ast.walk(tree) for child in ast.iter_child_nodes(parent)}
    lines = source.splitlines(keepends=True)
    offsets = [0]
    for line in lines:
        offsets.append(offsets[-1] + len(line))
    def offset(line, byte):
        return offsets[line - 1] + len(lines[line - 1].encode()[:byte].decode())
    edits = []
    fragments = {}
    def migrate_fragments(values):
        # Retain argument boundaries across concatenated fixture fragments.
        return migrate_source('\0'.join(value if value is not None else 'MIGRATION_ARGUMENT'
                                       for value in values)).split('\0')
    for node in ast.walk(tree):
        if not isinstance(node, ast.BinOp) or not isinstance(node.op, ast.Add):
            continue
        parent = parents.get(node)
        if isinstance(parent, ast.BinOp) and isinstance(parent.op, ast.Add):
            continue
        def leaves(part):
            if isinstance(part, ast.BinOp) and isinstance(part.op, ast.Add):
                return leaves(part.left) + leaves(part.right)
            return [part]
        parts = leaves(node)
        values = [p.value if isinstance(p, ast.Constant) and isinstance(p.value, str) else None for p in parts]
        for part, value, migrated in zip(parts, values, migrate_fragments(values)):
            if value is not None:
                fragments[part] = migrated
    for node in ast.walk(tree):
        if not isinstance(node, (ast.Constant, ast.JoinedStr)):
            continue
        ancestor = parents.get(node)
        nested = False
        while ancestor is not None:
            if isinstance(ancestor, ast.JoinedStr):
                nested = True
                break
            ancestor = parents.get(ancestor)
        if nested:
            continue
        start, end = offset(node.lineno, node.col_offset), offset(node.end_lineno, node.end_col_offset)
        original = source[start:end]
        if isinstance(node, ast.Constant):
            if not isinstance(node.value, str):
                continue
            changed = fragments.get(node, migrate_source(node.value))
            if changed != node.value:
                edits.append((start, end, repr(changed)))
        else:
            cloned = copy.deepcopy(node)
            values = [p.value if isinstance(p, ast.Constant) else None for p in cloned.values]
            changed = False
            for part, old, migrated in zip(cloned.values, values, migrate_fragments(values)):
                if old is not None and old != migrated:
                    part.value = migrated
                    changed = True
            if changed:
                edits.append((start, end, ast.unparse(cloned)))
    for start, end, changed in sorted(edits, reverse=True):
        source = source[:start] + changed + source[end:]
    return source


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument('paths', nargs='+', type=Path)
    cli.add_argument('--write', action='store_true')
    args = cli.parse_args()
    for path in args.paths:
        source = path.read_text(encoding='utf-8')
        result = migrate_python(source) if path.suffix == '.py' else migrate_source(source)
        if result != source:
            print(path)
            if args.write:
                path.write_text(result, encoding='utf-8', newline='\n')


if __name__ == '__main__':
    main()
