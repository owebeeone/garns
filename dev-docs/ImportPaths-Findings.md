# Import filename policy checkpoint

The operator selected forward slashes as the canonical import separator and
required backslashes in decoded import filenames to be errors. Scope: Python
loader/linker, Rust linker, focused tests and documentation. Grammar, parser
semantics, Taut and native filesystem/network-path normalization are unchanged.

Python and Rust now report E_IMPORT_PATH before looking up a backslash-containing
filename, including a backslash supplied by a Unicode escape. The Python loader
does not follow that invalid import. File-scope and deployment imports are covered.
Native document paths remain accepted by the existing normalization layer.

Validation: two Rust tests, three Python tests with four subtests, and one test
through a freshly built stable-ABI native wheel pass. No broad regression was run.
These import-policy edits are uncommitted. The earlier scalar golden/ABI3 slice
was committed locally before this task; no push was requested for that checkpoint.

## Outside-scope environment finding

A full Python semantic run in the isolated test environment imports
`yidl_dataclass` from `garns/frontend/creation_arguments.py:4`, but the repository's
`requirements.txt` lists only Lark. That environment therefore raises
ModuleNotFoundError during unrelated semantic checks. This is a confirmed runtime
dependency gap for that execution path, not an import-policy failure. The focused
Python tests exercise the loader and linker directly, and the native graph test
covers the production Rust entry. No dependency change was needed for this task.
A separate follow-up can establish the intended Python semantic dependency setup
and document/install it. This does not block the requested filename rule.
