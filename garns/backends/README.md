# Backend capability plugins

The built-in PostgreSQL, MongoDB and SQLite profiles implement pure capability
admission under a shared interface. They do not yet generate commands, load a
logical schema IR, connect to a database or change `garns analyze` behavior.

Use `backend(name).admit(profile, requirements)`. `describe()` identifies the API
and plugin revisions and supported major families. Requirements have positioned
source/instance/binding context. Unknown features, unsupported major families,
insufficient version precision and known incompatible settings produce errors.
Unknown configuration becomes explicit startup checks; `compilable` can be true
while `ready` is false. Neither property certifies a generated program.

The initial semantic probes cover database-enforced foreign keys and deferred
foreign keys within one database, atomic multi-record transactions in one database,
and a virtual generated column restricted to a pure built-in scalar expression.
These are primitive probes, not admission of arbitrary schemas or expressions.
No implicit emulation is implemented.

Each plugin computes answers from version/configuration selectors rather than
maintaining a capability table per release. Future schema lowering must derive
requirements from the logical IR plus physical mapping, preserve those assumptions
in its output, and verify the real deployment before execution.

See the [interface and logical IR design](../../dev-docs/BackendPluginInterface.md)
and [cross-backend fixture tests](../../tests/test_backends.py). Fixtures test
semantic instantiation plus explicitly selected capability probes; they are not
end-to-end lowering tests yet.
