"""Gate 0 probe: cost of handing the Rust prototype's results to Python.

Run from the member root with the native extension importable, either installed or
built into a scratch directory placed first on PYTHONPATH:
    python -B tools/probes/gate0_handoff.py [--json OUT.json]

`prototype_resolve` parses the source on the caller's thread, then resolves it on the
sized thread with the GIL released and renders its creations there, then releases the
syntax tree. It reports `parse_ms` (parsing), `resolve_ms` (resolution: starting the
sized thread, resolving and rendering on it, and joining it), `render_ms` (the
creation rendering included in resolution) and `release_ms` (releasing the syntax tree).

The handoff is measured two ways, and in each case Python reads every instance:
- copy: every instance, term and pack array is built as Python objects up front;
- handle: Python reads instances lazily through a Rust-backed object.
For one call, handoff_ms = call_ms + read_ms - parse_ms - release_ms - resolve_ms:
everything the call and the reads cost beyond the work of `prototype::resolve` itself,
among it the call, the summary, building the copy or the handle, and the reads. This is
the attribution of the 6f7fa8e probe, whose subtracted `resolve_ms` covered parsing,
resolution and releasing the syntax tree; the release is the same in every mode.
Those historical readings remain: handoff% = 100 * handoff_ms / resolve_ms of the
same call; with_release% also counts release_ms as handoff. Before remediation,
creation rendering ran in the Python summary. Its relocation for stack safety must
not erase that handoff cost (D-13): the decisive reading adds render_ms to handoff_ms
and uses resolve_ms - render_ms as its denominator. Tree release is excluded because
it is unchanged baseline work. No cost is charged twice. The plan's target remains
20% at every shape and depth; rendering is not removed from the measured total call.

Method: for each shape and depth, each mode is warmed up once and then timed once;
every result is freed (del, then gc.collect()) outside the timed window. Depths 1, 16
and 256 stand for the small results most unit tests produce. The last section times the
parts of the fixed per-call cost at depth 1, as medians over repeated calls.
"""
import argparse
import gc
import json
import platform
import statistics
import sys
import time

import _garns_native as native

DEPTHS = (1, 16, 256, 1_024, 4_096, 16_384, 65_536)
MAX_DEPTH = 65_544        # room for 65,536 levels and a few more
SMALL_MAX_DEPTH = 64      # a small reservation, for comparison at depth 1
TARGET = 20.0             # percent of resolution time
FIXED_COST_CALLS = 200    # timed calls per mode for the depth-1 breakdown
EXPECTED = {'chain': 'Use[Integer]', 'peeling': 'Use[Text]'}
REPORTED = ('parse_ms', 'resolve_ms', 'render_ms', 'thread_start_ms', 'join_ms', 'release_ms',
            'summary_ms', 'build_ms', 'deepest', 'stack_bytes', 'stack_reservation')


def counted_chain(depth):
    return ('module C[value N:Integer] {public alias T = C[N-1].T} '
            'specialize module C[0] {public alias T = Integer} '
            f'module Use[type V] {{}} create Use[C[{depth}].T] as k')


def peeling(length):
    elements = ', '.join(['Integer'] * length)
    return ('module Count[...Xs]; specialize module Count[] {public alias T = Text} '
            'specialize[type H, ...Rest] module Count[H, Rest...] {public alias T = Count[Rest...].T} '
            f'module Use[type V] {{}} create Use[Count[{elements}].T] as k')


SHAPES = (('chain', counted_chain), ('peeling', peeling))


def read_summary(result):
    return len(result['creations'])


def read_copy(result):
    total = 0
    for family, arguments in result['instances']:
        total += len(family) + len(arguments)
    return total


def read_handle(result):
    handle = result['handle']
    total = 0
    for index in range(handle.instance_count()):
        family, arguments = handle.instance(index)
        total += len(family) + len(arguments)
    return total


READERS = {'summary': read_summary, 'copy': read_copy, 'handle': read_handle}


def call(source, mode, max_depth=MAX_DEPTH):
    """One call and read, timed. Garbage is collected before the timed window; the
    caller frees the result after it."""
    gc.collect()
    start = time.perf_counter()
    result = native.prototype_resolve(source, max_depth, mode)
    returned = time.perf_counter()
    READERS[mode](result)
    done = time.perf_counter()
    return result, (returned - start) * 1e3, (done - returned) * 1e3


def check(result, shape):
    assert not result['diagnostics'], result['diagnostics']
    assert result['creations'] == [('k', EXPECTED[shape])], result['creations']


def record(result, call_ms, read_ms):
    row = {key: result[key] for key in REPORTED}
    row['call_ms'] = call_ms
    row['read_ms'] = read_ms
    row['handoff_ms'] = call_ms + read_ms - row['parse_ms'] - row['release_ms'] - row['resolve_ms']
    row['handoff_pct'] = 100 * row['handoff_ms'] / row['resolve_ms']
    row['with_release_pct'] = 100 * (row['handoff_ms'] + row['release_ms']) / row['resolve_ms']
    row['resolve_without_render_ms'] = row['resolve_ms'] - row['render_ms']
    if row['resolve_without_render_ms'] <= 0:
        raise ValueError('resolution excluding rendering must be positive')
    row['handoff_with_render_ms'] = row['handoff_ms'] + row['render_ms']
    row['handoff_with_render_pct'] = 100 * row['handoff_with_render_ms'] / row['resolve_without_render_ms']
    # What the call costs beyond the parts the binding times itself: argument
    # conversion, releasing and reacquiring the GIL, and returning the result.
    row['python_call_ms'] = (call_ms - row['parse_ms'] - row['resolve_ms'] - row['release_ms']
                             - row['summary_ms'] - row['build_ms'])
    row['work_ms'] = row['resolve_ms'] - row['thread_start_ms'] - row['join_ms']
    return row


def measure(source, shape, mode, max_depth=MAX_DEPTH):
    """Warm the mode up once, then time it once; both results are freed outside the
    timed window."""
    warm, _, _ = call(source, mode, max_depth)
    check(warm, shape)
    del warm
    gc.collect()
    result, call_ms, read_ms = call(source, mode, max_depth)
    check(result, shape)
    row = record(result, call_ms, read_ms)
    del result
    gc.collect()
    return row


def fixed_costs(shape, make, mode, calls, max_depth=MAX_DEPTH):
    """Medians of every part over `calls` timed calls at depth 1."""
    source = make(1)
    warm, _, _ = call(source, mode, max_depth)
    check(warm, shape)
    del warm
    rows = []
    for _ in range(calls):
        result, call_ms, read_ms = call(source, mode, max_depth)
        check(result, shape)
        rows.append(record(result, call_ms, read_ms))
        del result
    gc.collect()
    return {key: statistics.median(row[key] for row in rows) for key in rows[0]}


def trivial_method_call(calls):
    """Median cost of one Rust method call from Python (`instance_count`), as a
    reference for the call overhead."""
    result = native.prototype_resolve(counted_chain(1), MAX_DEPTH, 'handle')
    handle = result['handle']
    times = []
    for _ in range(calls):
        start = time.perf_counter()
        handle.instance_count()
        times.append((time.perf_counter() - start) * 1e3)
    return statistics.median(times)


def main():
    options = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    options.add_argument('--json', help='also write every row to this file')
    options.add_argument('--calls', type=int, default=FIXED_COST_CALLS,
                         help='timed calls per mode for the depth-1 breakdown')
    arguments = options.parse_args()

    print(f'python {sys.version.split()[0]} on {platform.platform()}; extension {native.__file__}')
    print(f'max_depth {MAX_DEPTH}; target: handoff <= {TARGET:.0f}% of resolution time')
    print('handoff_ms = call_ms + read_ms - parse_ms - release_ms - resolve_ms; handoff% = handoff_ms / resolve_ms '
          '(the same call\'s resolution: thread start, run, render, join); with_release% adds release_ms')
    print('decisive D-13 reading: render-inclusive% = 100 * (handoff_ms + render_ms) / '
          '(resolve_ms - render_ms); unchanged syntax-tree release remains excluded')
    print()
    header = (f"{'shape':8} {'depth':>6} {'mode':6} {'parse_ms':>9} {'release_ms':>10} {'resolve_ms':>10} "
              f"{'call_ms':>9} {'read_ms':>8} {'handoff_ms':>10} {'handoff%':>8} {'with_release%':>13} "
              f"{'render_ms':>9} {'render-incl%':>13}  verdict")
    print(header)
    rows = []
    for shape, make in SHAPES:
        for depth in DEPTHS:
            source = make(depth)
            for mode in ('copy', 'handle'):
                row = measure(source, shape, mode)
                row.update(shape=shape, depth=depth, mode=mode)
                rows.append(row)
                verdict = 'met' if row['handoff_with_render_pct'] <= TARGET else 'MISSED'
                print(f"{shape:8} {depth:6} {mode:6} {row['parse_ms']:9.3f} {row['release_ms']:10.3f} "
                      f"{row['resolve_ms']:10.3f} {row['call_ms']:9.3f} {row['read_ms']:8.3f} "
                      f"{row['handoff_ms']:10.3f} {row['handoff_pct']:7.1f}% {row['with_release_pct']:12.1f}%  "
                      f"{row['render_ms']:9.4f} {row['handoff_with_render_pct']:12.1f}% "
                      f"{verdict}")
    handle_rows = [row for row in rows if row['mode'] == 'handle']
    missed = [f"{row['shape']} {row['depth']}" for row in handle_rows if row['handoff_with_render_pct'] > TARGET]
    print()
    print(f"lazy handle, rendering included, within {TARGET:.0f}% at every point of this run: "
          f"{'yes' if not missed else 'no, missed at ' + ', '.join(missed)}")

    print()
    print(f'parts of the fixed per-call cost at depth 1 (ms, median of {arguments.calls} calls per mode, '
          f'reservation {handle_rows[0]["stack_reservation"]} bytes):')
    parts = ('call_ms', 'python_call_ms', 'parse_ms', 'release_ms', 'resolve_ms', 'thread_start_ms',
             'work_ms', 'join_ms', 'summary_ms', 'build_ms', 'read_ms', 'handoff_ms', 'handoff_pct',
             'with_release_pct', 'render_ms', 'resolve_without_render_ms',
             'handoff_with_render_ms', 'handoff_with_render_pct')
    print(f"{'shape':8} {'mode':7} " + ' '.join(f'{part[:-3] if part.endswith("_ms") else part:>12}'
                                                  for part in parts))
    breakdown = []
    for shape, make in SHAPES:
        for mode in ('summary', 'copy', 'handle'):
            medians = fixed_costs(shape, make, mode, arguments.calls)
            medians.update(shape=shape, mode=mode, max_depth=MAX_DEPTH)
            breakdown.append(medians)
            print(f'{shape:8} {mode:7} ' + ' '.join(f'{medians[part]:12.4f}' for part in parts))
    small = fixed_costs('chain', counted_chain, 'summary', arguments.calls, SMALL_MAX_DEPTH)
    small.update(shape='chain', mode='summary', max_depth=SMALL_MAX_DEPTH)
    breakdown.append(small)
    print(f'with max_depth {SMALL_MAX_DEPTH} (reservation {small["stack_reservation"]:.0f} bytes), chain summary: '
          f'thread_start {small["thread_start_ms"]:.4f}, work {small["work_ms"]:.4f}, '
          f'join {small["join_ms"]:.4f}, resolve {small["resolve_ms"]:.4f} ms')
    method_ms = trivial_method_call(arguments.calls)
    print(f'one trivial Rust method call from Python (instance_count): {method_ms:.4f} ms')
    print('python_call = call - parse - release - resolve - summary - build: argument conversion, '
          'releasing and reacquiring the GIL, returning the result; work = resolve - thread_start - join')

    if arguments.json:
        with open(arguments.json, 'w', encoding='utf-8') as out:
            json.dump({'python': sys.version, 'platform': platform.platform(),
                       'extension': native.__file__, 'max_depth': MAX_DEPTH, 'target_pct': TARGET,
                       'rows': rows, 'fixed_costs': breakdown, 'trivial_method_call_ms': method_ms},
                      out, indent=1)


if __name__ == '__main__':
    main()
