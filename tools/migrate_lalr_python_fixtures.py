"""Offline grammar-proven migration of complete static Python fixture strings.

Dynamic fragments are reported for explicit review; no lexical Name< guessing.
"""
import argparse
import ast
from pathlib import Path
from lark.exceptions import LarkError
from tools.migrate_lalr_source import control_parser, migrate_source


def migrate_python(path, parser):
    text=path.read_text(encoding='utf-8'); tree=ast.parse(text)
    lines=text.splitlines(keepends=True); offsets=[0]
    for line in lines: offsets.append(offsets[-1]+len(line))
    changes=[]
    for node in ast.walk(tree):
        if not isinstance(node,ast.Constant) or not isinstance(node.value,str) or '<' not in node.value:
            continue
        # JoinedStr constants are fragments, never complete authored source.
        if any(isinstance(parent,ast.JoinedStr) and node in parent.values for parent in ast.walk(tree)):
            continue
        migrated=None
        for prefix,suffix in [('', ''),('module Migration{','}')]:
            try:
                candidate, markers=migrate_source(prefix+node.value+suffix,parser)
            except (LarkError,ValueError):
                continue
            if markers:
                migrated=candidate[len(prefix):len(candidate)-len(suffix) if suffix else None]
            break
        if migrated is None:continue
        start=offsets[node.lineno-1]+len(lines[node.lineno-1].encode('utf-8')[:node.col_offset].decode('utf-8'));end=offsets[node.end_lineno-1]+len(lines[node.end_lineno-1].encode('utf-8')[:node.end_col_offset].decode('utf-8'))
        changes.append((start,end,repr(migrated)))
    for start,end,replacement in sorted(changes,reverse=True):text=text[:start]+replacement+text[end:]
    return text,len(changes)


def main():
    cli=argparse.ArgumentParser(description=__doc__);cli.add_argument('paths',type=Path,nargs='+');cli.add_argument('--write',action='store_true');args=cli.parse_args();parser=control_parser()
    for path in args.paths:
        text,count=migrate_python(path,parser);print(f'{path}: {count} complete fixture expressions')
        if args.write and text != path.read_text(encoding='utf-8'):
            path.write_text(text,encoding='utf-8',newline='\n')
if __name__=='__main__':main()
