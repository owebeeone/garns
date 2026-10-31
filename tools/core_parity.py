#!/usr/bin/env python3
"""Phase-scoped parity for the Rust resolver's core (Rust resolver plan, Phase 2).

The core covers what the Python reference does before checking: loading, static path
admission, declaration collection, scopes, imports and exports. Python's state after
that point (`Resolver.__init__` followed by `link_file` for every file, exactly as
`Resolver.run` begins) is dumped in a canonical form; the Rust core must produce the
identical dump for every program.

    python tools/core_parity.py capture PROGRAMS.json   # programs the unit suite runs
    python tools/core_parity.py dump PROGRAMS.json OUT.jsonl
    python tools/core_parity.py compare A.jsonl B.jsonl
"""
import json
import os
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path[:0] = [str(ROOT), str(ROOT / 'tests'), str(ROOT / 'tools')]


# ---- Capture: every distinct program the unit suite gives the promoted resolver -----

def capture(out_path):
    from garns import parser as garns_parser
    import garns
    from garns.frontend.resolver import Resolver
    import run_tests

    sources = {}
    original_tree_document = garns_parser.tree_document

    def tree_document(tree, source, path, *args, **kwargs):
        document = original_tree_document(tree, source, path, *args, **kwargs)
        sources[document.get('source_sha256')] = source
        return document

    garns_parser.tree_document = tree_document
    garns.tree_document = tree_document
    programs = {}
    original_init = Resolver.__init__

    def init(self, documents, *args, **kwargs):
        files = sorted((str(Path(path)), document.get('source_sha256')) for path, document in documents.items())
        key = json.dumps(files)
        if key not in programs and all(sha in sources for _, sha in files):
            programs[key] = {'files': [{'path': path, 'source': sources[sha]} for path, sha in files]}
        original_init(self, documents, *args, **kwargs)

    Resolver.__init__ = init
    suite = run_tests.build_suite(['unit'])
    for module in list(sys.modules.values()):
        for holder in (module, getattr(module, 'syntax', None)):
            if getattr(holder, 'tree_document', None) is original_tree_document:
                holder.tree_document = tree_document
    with open(os.devnull, 'w') as sink:
        unittest.TextTestRunner(stream=sink, verbosity=0).run(suite)
    with open(out_path, 'w', encoding='utf-8') as out:
        json.dump({'schema': 'garns.core-programs.v1', 'programs': list(programs.values())}, out)
    print(f'captured {len(programs)} distinct programs -> {out_path}')
    return 0


# ---- Python reference dump ------------------------------------------------------------

def _position(node):
    span = node.get('span', {}) if isinstance(node, dict) else {}
    return [span.get('line', 1), span.get('column', 1)]


def python_dump(files):
    """Canonical core state of the Python reference for one program."""
    from garns import parser as garns_parser
    from garns.frontend.resolver import Resolver
    from garns.frontend.model import Ref

    parser = python_dump.parser = getattr(python_dump, 'parser', None) or garns_parser.make_parser()
    documents = {}
    for item in files:
        path = Path(item['path'])
        documents[path] = garns_parser.tree_document(
            garns_parser.parse_text(item['source'], parser), item['source'], str(path))
    resolver = Resolver(documents)
    for path in resolver.files:
        resolver.attempt(resolver.link_file, path)
    root_names = {scope_id: str(path) for path, scope_id in
                  ((path, id(scope)) for path, scope in resolver.files.items())}
    symbol_index = {id(symbol): index for index, symbol in enumerate(resolver.symbols)}

    def where(symbol):
        if symbol is None:
            return None
        if id(symbol) in symbol_index:
            return ['symbol', symbol_index[id(symbol)]]
        return ['other', symbol.kind, symbol.name, str(symbol.file), *_position(symbol.node)]

    def scope_owner(scope):
        current = scope
        while current is not None:
            if current.owner is not None:
                return where(current.owner)
            if id(current) in root_names:
                return ['file', root_names[id(current)]]
            current = current.parent
        return None

    def names(scope):
        if scope is None:
            return None
        return sorted([name, where(ref.symbol) if isinstance(ref, Ref) else None]
                      for name, ref in scope.names.items())

    symbols = []
    for symbol in resolver.symbols:
        symbols.append({
            'name': symbol.name, 'kind': symbol.kind, 'file': str(symbol.file),
            'at': _position(symbol.node), 'visibility': symbol.visibility,
            'flags': sorted(symbol.flags), 'scope': scope_owner(symbol.scope),
            'declared_type': symbol.declared_type is not None,
            'declaration_only': bool(symbol.declaration_only),
            'formals': [{'name': f.name, 'flags': sorted(f.flags), 'visibility': f.visibility,
                         'constraint': f.constraint is not None, 'default': f.default is not None,
                         'formals': len(f.formals)} for f in symbol.formals],
            'members': names(symbol.members),
        })
    return {
        'symbols': symbols,
        'files': {str(path): names(scope) for path, scope in resolver.files.items()},
        'exports': {str(path): sorted([name, where(ref.symbol)] for name, ref in exports.items())
                    for path, exports in resolver.exports.items()},
        'diagnostics': sorted([d.code, d.message, d.file, d.line, d.column,
                               sorted(json.dumps(n, sort_keys=True) for n in d.related)]
                              for d in resolver.diagnostics),
    }


def dump(programs_path, out_path, engine='python'):
    programs = json.load(open(programs_path, encoding='utf-8'))['programs']
    if engine == 'rust':
        import _garns_native
        # The reference resolves document paths itself (Path.resolve); Rust receives
        # them resolved, as the Python facade will pass them.
        produce = lambda files: json.loads(_garns_native.core_dump(json.dumps(
            [{'path': str(Path(f['path']).resolve()), 'source': f['source']} for f in files])))
    else:
        produce = python_dump
    failures = 0
    with open(out_path, 'w', encoding='utf-8') as out:
        for index, program in enumerate(programs):
            try:
                result = produce(program['files'])
            except Exception as failure:   # recorded, compared like any other result
                result = {'raised': f'{type(failure).__name__}: {str(failure)[:300]}'}
                failures += 1
            out.write(json.dumps({'index': index, 'dump': result}, sort_keys=True) + '\n')
    print(f'dumped {len(programs)} programs with {engine} ({failures} raised) -> {out_path}')
    return 0


def compare(a_path, b_path, limit=15):
    load = lambda p: {row['index']: row['dump'] for row in map(json.loads, open(p, encoding='utf-8'))}
    a, b = load(a_path), load(b_path)
    differing = [i for i in sorted(set(a) | set(b)) if a.get(i) != b.get(i)]
    for index in differing[:limit]:
        left, right = a.get(index, {}), b.get(index, {})
        fields = sorted(k for k in set(left) | set(right) if left.get(k) != right.get(k))
        print(f'program {index}: differs in {", ".join(fields)}')
    print(f'{len(a)} programs compared; {len(differing)} differ')
    return 0 if not differing else 1


def main(argv=None):
    argv = list(sys.argv[1:] if argv is None else argv)
    if argv[:1] == ['capture']:
        return capture(argv[1])
    if argv[:1] == ['dump']:
        return dump(argv[1], argv[2], argv[3] if len(argv) > 3 else 'python')
    if argv[:1] == ['compare']:
        return compare(argv[1], argv[2])
    print(__doc__)
    return 2


if __name__ == '__main__':
    sys.exit(main())
