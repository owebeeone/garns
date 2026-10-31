"""Gate 0 probe: cost of handing the Rust prototype's results to Python.

Run from the member root with the lane's native wheel installed:
    python -B tools/probes/gate0_handoff.py

For each program shape and depth, resolution runs in Rust with the GIL released. The
handoff is then measured two ways, and in each case Python reads every instance:
- copy: every instance, term and pack array is built as Python objects up front;
- handle: Python reads instances lazily through a Rust-backed object.
The plan's target (Rust resolver plan, Phase 1): handoff adds at most 20% to resolution.
"""
import time

import _garns_native as native


def counted_chain(depth):
    return ('module C[value N:Integer] {public alias T = C[N-1].T} '
            'specialize module C[0] {public alias T = Integer} '
            f'module Use[type V] {{}} create Use[C[{depth}].T] as k')


def peeling(length):
    elements = ', '.join(['Integer'] * length)
    return ('module Count[...Xs]; specialize module Count[] {public alias T = Text} '
            'specialize[type H, ...Rest] module Count[H, Rest...] {public alias T = Count[Rest...].T} '
            f'module Use[type V] {{}} create Use[Count[{elements}].T] as k')


def read_copy(result):
    total = 0
    for family, arguments in result['instances']:
        total += len(family) + len(arguments)
    return total


def read_handle(handle):
    total = 0
    for index in range(handle.instance_count()):
        family, arguments = handle.instance(index)
        total += len(family) + len(arguments)
    return total


def main():
    print(f"{'shape':8} {'depth':>6} {'resolve_ms':>10} {'copy_ms':>8} {'copy%':>6} "
          f"{'handle_ms':>9} {'handle%':>7}  creation")
    for shape, make in (('chain', counted_chain), ('peeling', peeling)):
        for depth in (1_024, 4_096, 16_384, 65_536):
            source = make(depth)
            native.prototype_resolve(source, 65_544, 'summary')   # warm the parser
            summary = native.prototype_resolve(source, 65_544, 'summary')
            resolve_ms = summary['resolve_ms']
            start = time.perf_counter()
            copied = native.prototype_resolve(source, 65_544, 'copy')
            read_copy(copied)
            copy_ms = (time.perf_counter() - start) * 1e3 - copied['resolve_ms']
            start = time.perf_counter()
            handled = native.prototype_resolve(source, 65_544, 'handle')
            read_handle(handled['handle'])
            handle_ms = (time.perf_counter() - start) * 1e3 - handled['resolve_ms']
            assert not summary['diagnostics'], summary['diagnostics']
            print(f"{shape:8} {depth:6} {resolve_ms:10.1f} {copy_ms:8.1f} {100 * copy_ms / resolve_ms:5.0f}% "
                  f"{handle_ms:9.1f} {100 * handle_ms / resolve_ms:6.0f}%  {summary['creations'][0][1]}")


if __name__ == '__main__':
    main()
