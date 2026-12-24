"""Replay saved core programs through Rust and compare with archived evidence.

    python tools/core_parity.py dump PROGRAMS.json OUT.jsonl rust
    python tools/core_parity.py compare A.jsonl B.jsonl

The Python capture and reference dump commands belong to the pinned
pre-retirement revision described in README.md.
"""
import json
import sys
from pathlib import Path

def dump(programs_path, out_path, engine='rust'):
    programs = json.load(open(programs_path, encoding='utf-8'))['programs']
    if engine == 'rust':
        import _garns_native
        # The reference resolves document paths itself (Path.resolve); Rust receives
        # them resolved, as the Python facade will pass them.
        produce = lambda files: json.loads(_garns_native.core_dump(json.dumps(
            [{'path': str(Path(f['path']).resolve()), 'source': f['source']} for f in files])))
    else:
        raise ValueError('Python reference dumps are archived')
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
    if argv[:1] == ['dump'] and len(argv) == 4 and argv[3] == 'rust':
        return dump(argv[1], argv[2], argv[3])
    if argv[:1] == ['compare']:
        return compare(argv[1], argv[2])
    print(__doc__)
    return 2


if __name__ == '__main__':
    sys.exit(main())
