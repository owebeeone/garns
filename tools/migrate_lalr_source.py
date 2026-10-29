"""Offline application-marker migration using the immutable Earley control grammar.

This tool is deliberately separate from compiler parsing. It preserves formal
headers and comparison operators; ambiguous token roles require manual review.
"""
from pathlib import Path
import argparse
import subprocess
from lark import Lark
from lark.parsers.earley_forest import SymbolNode, TokenNode

CONTROL_REVISION = '0692ecfb5fa9e6145a54c1d1b7a392a226b70b31'


def control_parser():
    grammar = subprocess.check_output(['git', 'show', CONTROL_REVISION+':garns/grammar.lark'],
                                     cwd=Path(__file__).resolve().parents[1], text=True)
    return Lark(grammar, parser='earley', ambiguity='forest', keep_all_tokens=True,
                propagate_positions=True, maybe_placeholders=False)


def migrate_source(source, parser=None):
    forest = (parser or control_parser()).parse(source)
    stack, seen, openings, formals, comparisons = [forest], set(), set(), set(), set()
    while stack:
        node = stack.pop()
        if id(node) in seen:
            continue
        seen.add(id(node))
        if isinstance(node, TokenNode):
            token = node.token
            if token.type == 'LESSTHAN':
                openings.add(token.start_pos)
            elif token.type == 'COMP_OP':
                comparisons.add(token.start_pos)
        elif isinstance(node, SymbolNode) and not node.is_intermediate and node.s.name == 'template_parameters':
            formals.add(node.start)
        stack.extend(getattr(node, 'children', ()))
    replacements = openings - formals
    ambiguous = replacements & comparisons
    if ambiguous:
        raise ValueError('application/comparison ambiguity at offsets '+str(sorted(ambiguous)))
    result = source
    for offset in sorted(replacements, reverse=True):
        result = result[:offset]+'::'+result[offset:]
    return result, tuple(sorted(replacements))


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument('paths', type=Path, nargs='+')
    cli.add_argument('--write', action='store_true')
    args = cli.parse_args()
    parser = control_parser()
    for path in args.paths:
        source = path.read_text(encoding='utf-8')
        migrated, offsets = migrate_source(source, parser)
        print(f'{path}: {len(offsets)} application markers')
        if args.write:
            with path.open('w', encoding='utf-8', newline='') as target:
                target.write(migrated)

if __name__ == '__main__':
    main()
