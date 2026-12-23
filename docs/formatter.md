# Format GARNS source

Use a GARNS installation that includes the native formatter. Check for
`python -m garns fmt --help`. Rebuild the matching extension if it is missing.

Preview one file without changing it by running `python -m garns fmt model.garns`.
With no path, the formatter reads UTF-8 from standard input. For several files
choose a mode. Use ordinary files and give each path once.

```sh
python -m garns fmt --diff model.garns settings.garns
python -m garns fmt --check model.garns settings.garns
python -m garns fmt --write model.garns settings.garns
```

**Review the diff first.** Every parsed `++` operator becomes `+`, even with
unknown or invalid operands. Both spellings remain in the grammar. The
formatter preserves grouping, so `a ++ b + c` becomes `a + (b + c)`.
This can change validity. For example, `1 ++ 2` becomes integer addition.
A record rule using text addition can trigger `E_COLLECTION_TYPE` where
concatenation succeeded. Run check and analyze on a disposable copy before
adopting a migration. To keep an existing operator, leave that file unchanged.

Check and diff return 1 for changes. All modes return 0 for success without
outstanding differences and 2 for errors. Diagnostics go to stderr. Use
`--diagnostic-format=jsonl` for automation. Check validates formatting only.
To parse a file named fmt explicitly, use `python -m garns parse fmt`.

Use a clean checkout or make a backup and stop concurrent editors before
writing. The formatter prepares the whole batch before replacing any file.
It rejects symlinks and detects changed inputs before each replacement.
A writer racing the last check can still be overwritten. Each replacement
is atomic. A later I/O failure can leave earlier files changed. Restore
those paths from the backup if needed. Replacement creates a new inode,
so other hard links retain the original contents. Mode bits are copied.
Do not rely on preservation of ownership, extended attributes or ACLs.

## Style

The formatter uses four spaces, a 100-column target and opening braces on
the header line. It counts Unicode scalar values. Each new string fragment
must contain at least 60 source characters inside the quotes. Splits keep
the spaces in the preceding fragment. The initial implementation wraps direct
plain Text field defaults at spaces before safe ASCII characters. It leaves
other literal positions and uncertain Unicode boundaries intact. Expect
width warnings for indivisible names and literals. Uniform CRLF is retained.
Mixed endings become LF unless that would remove comment content.

## Try it

Download [input.garns](examples/formatter/input.garns),
[expected.garns](examples/formatter/expected.garns) and
[verify.py](examples/formatter/verify.py) into one directory.
Run `python verify.py` there to compare actual and expected bytes and check
that formatting again leaves the result unchanged.

For Python callers, `garns.formatter.format_source(source, filename)` returns
a result with `text`, `replacements` and `overflow` (line number and width).
Handle `FormatError` for formatting failures and `NativeUnavailable` for an
incompatible installation. The API never writes files.
