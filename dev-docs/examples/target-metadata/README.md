# Library-defined target metadata

Resolution-time library contracts and self-checks are proposed in the
[assertion draft specification](../../Assertions-DRAFT.md). That feature is not
implemented; the two example sources below are preserved as verified controls.

These two standalone GARNS examples demonstrate the target/template design goal:
a library defines the metadata vocabulary and validation, a use site supplies
only the options it needs, and resolution exposes a module that a backend can
consume. Schema, naming and migration options do not require dedicated grammar
constructs. Concepts express the library's requirements.

The examples are synthetic. Their field names and defaults are illustrative
contracts, not an implemented database backend contract. See
[target naming attachments](../../../TEMPLATES.md#target-naming-attachments) for
the existing attachment syntax and its implementation boundary.

## The two mechanisms

| | [TargetOptions.garns](TargetOptions.garns) | [TargetMembers.garns](TargetMembers.garns) |
|---|---|---|
| Recognition | An option exposes a string `Key` and a typed `Value` | Concepts probe resolvable public members such as `Schema` |
| Reader | One generic `ReadOption` template | One generic `ReadMember` template parameterized by a selector module family |
| Public use | `TargetOptions[...].Result` | `TargetMembers[...]` directly |
| Result | A `TargetData` application with fields in a fixed order | Public fields on the `TargetMembers` application |
| Reordering | Resolves to the same canonical `TargetData` application | Resolves to equal public field values; the input application still contains its original argument order |
| Grouped options | Each supplied module contributes one recognized key/value pair | A module can contribute several recognized members |

Evaluate the examples separately: each intentionally defines its own `Schema`,
`Prefix` and other option modules. The original examples are preserved unchanged.

## Compact use sites

Using the definitions from `TargetOptions.garns`:

```garns
module Mapping {
    public alias Data = TargetOptions[
        RenameFrom["old_orders"],
        Prefix["app_"],
        Migration[],
        Schema["sales"],
        Postfix["_v2"],
        Name["orders"]
    ].Result
}
```

Using the definitions from `TargetMembers.garns`:

```garns
module Mapping {
    public alias Data = TargetMembers[
        Migration[], Schema["sales"], Prefix["app_"],
        Postfix["_v2"], Name["orders"], RenameFrom["old_orders"]
    ]
    public alias SchemaName = Data.Schema
}
```

The second mechanism also accepts a module that supplies several entries:

```garns
module NamingBundle {
    public alias Schema = "sales"
    public alias Prefix = "app_"
}
module Mapping {
    public alias Data = TargetMembers[NamingBundle, Migration[]]
}
```

Both mechanisms expose `Schema`, `Prefix`, `Postfix`, `Name`, `RenameFrom` and
`IsMigration`. Omitted text entries become `""`, and an omitted migration option
becomes `false`. `Migration[]` means `true`; `Migration[false]` supplies an explicit
false value. These example defaults do not distinguish omission from an explicit
empty string. A scheme needing that distinction must retain presence information
or define an explicit unset representation.

The [Missing, typed-null and defaults draft](../../Missing-TypedNulls-Defaults-DRAFT.md)
specifies a more precise future presence contract and records the implementation
reconciliation needed. Optional omission is separate from nullable payloads. It
does not change the verified empty-string defaults in these example sources.

## Validation and extensibility

Duplicate entries are errors even when their values are equal. Named constraints
such as `NoDuplicateSchema` identify the duplicated field. In the member-based
example, a schema from a bundle and a separate `Schema[...]` option also conflict.
Text and Boolean payload types are checked. The examples do not invent additional
cross-field rules, such as requiring a migration whenever a rename hint exists;
such policies belong in the scheme's concepts.

`TargetOptions` rejects unrecognized keys. `TargetMembers` is structural: any
module supplying a recognized member can participate, and unrelated extra members
are tolerated. A module supplying no recognized member is rejected. Consequently,
the member-based example is not a closed-member-set validator; a typo alongside
another valid member is not automatically rejected as an unknown field.

Adding a supported field extends the library's selectors, checks, defaults and
output surface. The generic reader remains shared. This keeps the use-site
vocabulary in library code rather than adding metadata-specific compiler paths.

## Inheritance and resolver status

Inheritance could expose composed fields through bases, but the tested native
resolver did not resolve even this minimal inherited member:

```garns
module Base { public alias Schema = "sales" }
module Derived inherits Base {}
module Test { public alias A = Derived.Schema }
```

The program parsed, then lookup failed with `E_MEMBER`: `Derived` had no member
`Schema`. This is an observed implementation gap, not a restriction proposed for
the language. The supplied member-based example declares its final fields locally
and works without inheritance. Recursive parameterized inheritance, merging and
inherited-member conflicts were not validated by this probe.

## Verification and acceptance role

On 1 November 2026 the examples were checked through the native
[source-entry replay adapter](../../../native/resolver/examples/template_parity.rs):

- `TargetOptions`: 27 semantic queries, plus the exact deliverable usage. Checks
  covered canonical equality under reordering, six output values, defaults,
  subsets, all six duplicate kinds with named diagnostics, and invalid inputs.
- `TargetMembers`: 38 semantic queries, plus three queries against the exact
  deliverable. Checks covered reordered field values, defaults, bundles,
  overlapping entries, all six duplicate kinds, malformed payloads and unknown
  options. Extra-member tolerance was checked explicitly.

These historical checks used a captured native replay executable with SHA-256
`dc239aa9db4e98cb262c74d3453b7d3ff9d094c04461bd936d6e929b6384daa8`.
They establish the stated example behavior on that executable. They do not prove
Python CLI coverage, scheduler-only routing, growth bounds, inheritance support,
backend lowering or migration execution. No acceptance row is closed by adding
these documents.

The examples provide concrete cases for the
[single-resolver migration](../../RustResolver-MigrationBacklog.md): parsed source
must eventually produce the resolved metadata graph through one Rust scheduler,
with authoritative causes and no legacy or Python semantic fallback. That
acceptance must also count preflight, proof processing and consumer projection.
