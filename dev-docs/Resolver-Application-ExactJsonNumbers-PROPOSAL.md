# Exact integer JSON report configuration proposal

Status: approved by the user (“Enable the existing feature”); implementation and compatibility verification are in progress.

The phase-three task requires existing Python report behavior for arbitrary-size Integer literals. A concrete accepted reference View projection contains `1234567890123456789012345678901234567890` as a JSON number. Returning a rounded floating number or a string would change that contract. The GARNS native report currently constructs `serde_json::Value`; its default Number representation cannot retain that integer exactly. The resource checker currently reports explicit unsupported rather than silently rounding.

An isolated, offline probe of the already locked serde_json 1.0.154 demonstrates the supported route. Default features round-trip the literal as `1.2345678901234567e+39`; the existing arbitrary_precision feature round-trips the original 40 digits exactly. Probe source/manifests are in `/tmp/garns-serde-precision-probe/{default,exact}`; both compile offline with the already available package. No repository dependency, version or upstream source was changed for this probe.

The exact proposed manifest change is in `native/resolver/Cargo.toml`:

```diff
-serde_json = "1"
+serde_json = { version = "1", features = ["arbitrary_precision"] }
```

This adds no crate or version and changes no upstream implementation. After approval, the query serializer can use the exact Number path and remove only the demonstrated large-integer unsupported boundary. Verification must cover the 40-digit accepted View and negative integers, JSON round trips and native/Python record/parser checks affected by Cargo feature unification. Graph integer payloads remain their existing decimal strings; this feature is for JSON report numbers, not a new graph constant category or decimal arithmetic.

The current task brief explicitly lists dependency manifests as reference-only. The standing scope rule requires separate authorization for changes outside that stated boundary. This proposal makes the necessary local feature configuration concrete and reviewable before requesting that authorization. Alternative tagged strings plus wrapper reconstruction would introduce an extra report protocol and would not retain the direct native Rust Value/JSON number contract without broader adaptation.


## Approved boundary

The user explicitly approved enabling the existing feature. The sole dependency configuration exception is the serde_json line in `native/resolver/Cargo.toml`, with no new crate, package version or upstream change. The checked query serializer parses admitted integer tokens into exact JSON Numbers; graph integer payloads retain their existing decimal-string contract. The feature does not broaden the typed collection expression grammar or admit numeric evaluation.
