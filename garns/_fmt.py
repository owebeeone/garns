"""File handling for python -m garns fmt."""

from contextlib import ExitStack
from dataclasses import dataclass
import difflib
import io
import os
from pathlib import Path
import stat
import sys
import tempfile

from . import diagnostics as diag
from .formatter import FormatError, FormatResult, format_source
from .native_parser import NativeUnavailable


@dataclass(frozen=True)
class Job:
    name: str
    original: bytes
    info: os.stat_result | None
    result: FormatResult

    @property
    def changed(self):
        return self.original != self.result.text.encode("utf-8")


def _identity(info):
    # Windows path and handle queries can disagree on the meaning of ctime.
    # Use explicit creation time where available (Python 3.12+ on Windows).
    # POSIX ctime still detects metadata changes.
    stamp = info.st_ctime_ns
    if os.name == "nt":
        stamp = getattr(info, "st_birthtime_ns", stamp)
    return (info.st_dev, info.st_ino, info.st_size, info.st_mode,
            info.st_mtime_ns, stamp)


def _read(name):
    initial = os.lstat(name)
    if not stat.S_ISREG(initial.st_mode):
        raise FormatError(name, "expected a regular file, no symlinks")

    def opener(path, flags):
        return os.open(path, flags | getattr(os, "O_NOFOLLOW", 0)
                       | getattr(os, "O_NONBLOCK", 0))

    with open(name, "rb", opener=opener) as source:
        if _identity(initial) != _identity(os.fstat(source.fileno())):
            raise FormatError(name, "file changed before reading")
        data = source.read()
        if _identity(initial) != _identity(os.fstat(source.fileno())):
            raise FormatError(name, "file changed while reading")
    return data, initial


def _prepare(paths):
    seen = set()
    jobs = []
    for path in paths or [None]:
        name = "<stdin>" if path is None else path
        if path is None:
            raw, info = sys.stdin.buffer.read(), None
        else:
            raw, info = _read(path)
            key = (info.st_dev, info.st_ino)
            if key in seen:
                raise FormatError(path, "duplicate file")
            seen.add(key)
        try:
            source = raw.decode("utf-8")
        except UnicodeDecodeError as exc:
            raise FormatError(name, "expected UTF-8 input") from exc
        jobs.append(Job(name, raw, info, format_source(source, name)))
    return jobs


def _remove_staged(path, identity):
    try:
        current = path.lstat()
    except FileNotFoundError:
        return
    if (current.st_dev, current.st_ino) == identity:
        path.unlink()


def _write(jobs):
    # Preflight all outputs, then commit one atomic replacement at a time.
    pending = [job for job in jobs if job.changed]
    with ExitStack() as cleanup:
        staged = []
        for job in pending:
            with tempfile.NamedTemporaryFile(dir=Path(job.name).parent,
                                             delete=False) as output:
                tmp = Path(output.name)
                opened = os.fstat(output.fileno())
                cleanup.callback(_remove_staged, tmp, (opened.st_dev, opened.st_ino))
                output.write(job.result.text.encode("utf-8"))
                output.flush()
                os.fsync(output.fileno())
                mode = stat.S_IMODE(job.info.st_mode)
                if hasattr(os, "fchmod"):
                    os.fchmod(output.fileno(), mode)
                else:
                    os.chmod(tmp, mode)
                staged.append((tmp, _identity(os.fstat(output.fileno()))))
        try:
            for job, (tmp, fingerprint) in zip(pending, staged):
                raw, info = _read(job.name)
                if raw != job.original or _identity(info) != _identity(job.info):
                    raise FormatError(job.name, "file changed since formatting")
                if _identity(tmp.lstat()) != fingerprint:
                    raise FormatError(job.name, "staged file changed")
                os.replace(tmp, job.name)
        except (OSError, FormatError, KeyboardInterrupt) as exc:
            # A signal may arrive after rename succeeded but before Python
            # observed its return. Inspect destination identities, not a counter.
            done, untouched, uncertain = [], [], []
            for entry, (_, identity) in zip(pending, staged):
                try:
                    current = _identity(os.lstat(entry.name))
                except OSError:
                    uncertain.append(entry.name)
                    continue
                if current[:2] == identity[:2]:
                    done.append(entry.name)
                elif current == _identity(entry.info):
                    untouched.append(entry.name)
                else:
                    uncertain.append(entry.name)
            raise FormatError(None, f"{str(exc) or type(exc).__name__}. "
                              f"Replaced {done!r}, not replaced {untouched!r}, "
                              f"verify manually {uncertain!r}") from exc


def _diff(job):
    for line in difflib.unified_diff(
        io.StringIO(job.original.decode("utf-8")).readlines(),
        io.StringIO(job.result.text).readlines(),
        fromfile=job.name, tofile=job.name + " (formatted)"
    ):
        yield line
        if not line.endswith("\n"):
            yield "\n\\ No newline at end of file\n"


def main(argv=None):
    parser = diag.DiagnosticArgumentParser(
        prog="python -m garns fmt",
        description="Format GARNS to stdout (default). Replaces ++ with + "
                    "without type checking. Review the diff before writing.",
        epilog="Status 0 for success, 1 for check/diff changes, 2 for errors. "
               "Keep a backup and avoid concurrent edits during --write.")
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--check", action="store_true", help="check without writing")
    modes.add_argument("--diff", action="store_true", help="print unified differences")
    modes.add_argument("--write", action="store_true",
                       help="replace changed files atomically per file")
    diag.add_diagnostic_option(parser)
    parser.add_argument("paths", nargs="*", metavar="FILE",
                        help="regular files (default stdin)")
    args = parser.parse_args(argv)
    if args.write and not args.paths:
        parser.error("--write requires named files")
    if len(args.paths) > 1 and not (args.diff or args.check or args.write):
        parser.error("multiple files require --check, --diff or --write")
    mode = diag.DiagnosticFormat(args.diagnostic_format)
    try:
        jobs = _prepare(args.paths)
        notices = []
        for job in jobs:
            for line, width in job.result.overflow:
                notices.append(diag.record("W_FORMAT_WIDTH", f"{width} columns",
                                            job.name, line, 101,
                                            severity=diag.DiagnosticSeverity.WARNING))
            if job.result.replacements:
                notices.append(diag.record("W_FORMAT_PLUS",
                    f"{job.result.replacements} ++ replaced by + without type checking",
                    job.name, severity=diag.DiagnosticSeverity.WARNING))
        diag.emit(notices, mode)
        if args.write:
            _write(jobs)
        elif args.diff:
            for job in jobs:
                if job.changed:
                    sys.stdout.buffer.write("".join(_diff(job)).encode("utf-8"))
        elif not args.check:
            sys.stdout.buffer.write(jobs[0].result.text.encode("utf-8"))
        return int((args.check or args.diff) and any(job.changed for job in jobs))
    except KeyboardInterrupt:
        diag.emit([diag.record("E_FORMAT", "interrupted, verify requested files")], mode)
        return 2
    except (FormatError, OSError, NativeUnavailable) as exc:
        diag.emit([diag.record("E_FORMAT", str(exc), getattr(exc, "filename", None),
                               getattr(exc, "line", None), getattr(exc, "column", None))],
                  mode)
        return 2
