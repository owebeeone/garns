"""Detect even discarded blocking reads of logical source paths in native code."""
import errno
import os
from pathlib import Path
import select
import subprocess
import sys
import tempfile
import time
import unittest


def exercise(control):
    import _garns_native as native
    from garns import parse_document
    from garns.resolved_graph import from_documents

    root = Path(__file__).resolve().parent / 'data/native_schema'
    names = ('main.garns', 'schema.garns')
    files = {name: (root / name).read_text() for name in names}
    for expected, file, old, new in [
        (None, names[0], '', ''),
        ('E_NAME', names[1], 'city: City', 'city: Missing'),
        ('E_NO_SPECIALIZATION', names[0], 'Label["eu"]', 'Label["eu"],Label["us"]'),
        ('E_TEMPLATE_REQUIREMENT', names[0], '50, 1', '50, 51'),
    ]:
        sources = dict(files)
        sources[file] = sources[file].replace(old, new)
        if expected is None:
            docs = {name: parse_document(text, name) for name, text in sources.items()}
            if from_documents(docs, names[0]).state != "complete":
                raise AssertionError("loaded application did not complete")
        snapshot = native.parse_application_documents(list(sources.items()))
        for name in names:
            if control:
                try:
                    native.read_graph_json(name)
                except ValueError:
                    pass  # The pipe supplies EOF, so graph import must fail.
                print(name, flush=True)  # Reader has closed before the next poll.
            try:
                graph = snapshot.resolve(names[0])
            except ValueError as error:
                if error.code != expected:
                    raise
            else:
                if expected or native.import_graph_json(graph.to_json()).state != 'complete':
                    raise AssertionError(expected)
        snapshot.check()


@unittest.skipUnless(hasattr(os, 'mkfifo'), 'POSIX named pipes required')
class NativeReadTests(unittest.TestCase):
    def observe(self, control):
        with tempfile.TemporaryDirectory() as folder:
            paths = [Path(folder) / name for name in ('main.garns', 'schema.garns')]
            for path in paths:
                os.mkfifo(path)
            cmd = [sys.executable, '-B', str(Path(__file__).resolve()), control]
            with subprocess.Popen(cmd, cwd=folder, stdout=subprocess.PIPE) as child:
                seen = []
                deadline = time.monotonic() + 30
                try:
                    while child.poll() is None:
                        if time.monotonic() >= deadline:
                            self.fail('native file-access probe timed out')
                        for path in paths:
                            try:
                                fd = os.open(path, os.O_WRONLY | os.O_NONBLOCK)
                            except OSError as error:
                                if error.errno != errno.ENXIO:
                                    raise
                            else:
                                os.close(fd)
                                if control == 'control':
                                    # A very short writer open can finish before a
                                    # blocked FIFO reader wakes. Retry that handshake
                                    # until the child confirms the read has returned.
                                    while not select.select([child.stdout], [], [], 0.02)[0]:
                                        if time.monotonic() > deadline:
                                            self.fail('no read completion acknowledgement')
                                        try:
                                            os.close(os.open(path, os.O_WRONLY | os.O_NONBLOCK))
                                        except OSError as error:
                                            if error.errno != errno.ENXIO:
                                                raise
                                    self.assertEqual(child.stdout.readline().strip(), path.name.encode())
                                seen.append(path.name)
                        time.sleep(0.005)
                    self.assertEqual(child.returncode, 0)
                finally:
                    if child.poll() is None:
                        child.kill()
                return seen

    def test_no_native_source_reopen(self):
        self.assertEqual(self.observe('control'), ['main.garns', 'schema.garns'] * 4)
        self.assertEqual(self.observe('normal'), [])


if __name__ == '__main__':
    exercise(sys.argv[1] == 'control')
