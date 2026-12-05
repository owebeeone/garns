# ExpressionValues Templates Gate 2 — CODE-AXIS REVIEW

**Review object:** Gate 2 integration checkpoint, `HEAD^..HEAD` and `dev-docs/ExpressionValues-Templates-Checkpoint.md`, at `fd84aae759bf22d55dee448f5a94e774b1b5a663`. Implementation checkpoint; final acceptance remains later.

**Baseline:** `D:/projects/limbo/garns-wz/garns` HEAD was `fd84aae759bf22d55dee448f5a94e774b1b5a663` at both start and end. Sources were inspected using read-only `Get-Content`, `rg` and `git diff HEAD^ HEAD`.

**Date:** 29 October 2026

**Axis:** Code: architecture, public interfaces, shared algorithm ownership, declaration adapters, compatibility and alias integration. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one P2 finding blocks. I pre-commit to GO on a revision that resolves P2-1 as specified.

---

## 0. Evidence base

Read:

- The complete `dev-docs/ExpressionValues-Templates-PromptCode.md`.
- Member `AGENTS.md`, workspace `../AGENTS.md` and `../AGENTS_GWZ.md`.
- `C:/Users/gianni/.codex/skills/review-loop/SKILL.md`.
- Controlling documents: `ExpressionValues-DRAFT.md`, `ExpressionValues-ImplementationPlan-DRAFT.md`, `ExpressionValues-Integration.md`, `ExpressionValues-Templates-Checkpoint.md` and `ExpressionValues-Core-Verdict.md`. The normative immediate-substitution table and seven closure cases were inspected explicitly.
- Public value and template surfaces: `garns/values/__init__.py`, `frontend/template_core.py`, and the `TemplateArgument`, `BindingEnvironment` and related template structures in `frontend/module_structures.py`.
- Complete `frontend/substitution_context.py`, `frontend/specialization.py`, `frontend/templates.py`, `frontend/creation_selection.py` and `frontend/creation_probe.py`; relevant binding, collection, composition, resolver, semantics and module-creation code.
- `tests/test_generic_declarations.py` and `tests/test_constant_arguments.py`.
- The checkpoint diff, including grammar changes and declaration adapters.

Executed the permitted command from the member repository:

```powershell
$env:PYTHONPATH='tests'
../.venv/Scripts/python.exe -B -m unittest test_generic_declarations test_values test_value_evaluator test_constant_arguments test_module_creation test_frontend test_specialization test_postgresql_probe
```

Result: **114 tests passed**, in 39.109 seconds.

Executed no-write in-memory parser/Resolver/collector/creation probes for:

- A nondependent unknown alias target reached through a specialization pattern: both routes produced hard diagnostics.
- Cross-kind specializations of module, record and alias families: the Resolver rejected them, while the candidate route accepted or proceeded with the mismatched body.
- A concrete alias example confirming the candidate route resolved the mismatched specialization to `Integer`.

No files were modified and no git mutations or backend/database operations were performed. No current peer report was accessed.

## Problem, requirement provenance, and scope

The operator-authorized outcome is one common implementation of binding, evaluation, canonical identity, substitution, SFINAE, alias expansion and selection across templatable kinds, implemented on main with staged independent reviews. Gate 2 specifically claims shared context and alias integration across the Ref/Symbol and standalone candidate routes.

The observed integration problem is the coexistence of two frontend representations that must apply consistent template and alias rules. Shared scheduling, kind admission, matching, ordering, evaluation, substitution permission and expansion guards address that problem without introducing dependencies or backend work.

No infrastructure prerequisite or dependency change was introduced in this checkpoint. The changes inspected remain within the authorized grammar, frontend, tests and development-documentation boundary. Naming scopes, migrator and database architecture remain reference-only.

The defect below concerns a newly admitted specialization form and directly affects alias selection parity. It is not a demand for the deferred final all-family inventory or broader candidate expression-body support. A localized declaration-kind validation is sufficient; no broader rewrite is justified by this finding.

## 1. Findings

### [P2-1] Candidate selection accepts a specialization whose declaration kind differs from its family

**Classification:** Local root cause: missing declaration-adapter validation.

**Location:** `garns/frontend/creation_selection.py:34–55`, particularly the family-identity check at line 53, together with generalized specialization construction in `garns/frontend/module_collector.py:256–282`.

**Violated invariant:** A specialization must belong to a matching declaration family and retain that declaration kind. Ordinary declaration validity remains mandatory. The Ref route enforces this in `garns/frontend/specialization.py:129`; the candidate route checks target object identity but does not check whether the specialization body has the family's declaration kind.

**Reproduction:**

```garns
module M {
    public alias A<type T> = T;
    specialize type A<Text> = Integer
    public record Row {
        item: A<Text>
    }
}
export create M as x
```

Parse once, then run both supported frontend representations:

```python
report = Resolver({path: document}).run()
context = create_components(collect_modules({path: document}))
```

Observed results:

- Resolver reports `E_SPECIALIZATION_FAMILY`, with message `specialization needs a matching template family definition`.
- Candidate creation reports only `UNUSED` warnings for `Row` and `item`; it reports no error.
- Its `resolved_types` contains the field result:

```text
(<ArgumentTag.TYPE: 'type'>, 'Integer', ())
```

Thus `specialize type` is accepted as an implementation of an `alias` family and changes the resolved alias target.

Additional probes showed the same missing check when specializing a record family using `specialize type`, and when specializing a module family using `specialize record`. These are manifestations of the same root.

**Impact:** The entry points disagree on whether the source is valid. The candidate route can silently select a body of the wrong declaration category, changing alias targets and bypassing the family's declaration semantics. This affects the shared alias integration claimed at Gate 2.

**Required correction:** Validate specialization declaration-kind compatibility against its resolved family before admitting the candidate. Cover both Member declaration kinds and Module kinds. A mismatch is a hard declaration diagnostic, not candidate nonviability or primary fallback. Preserve matching-kind specialization behavior.

**Closure/regression tests:** Add the exact alias reproduction above to cross-route rejection tests. Add representative record/type and module/record mismatches, and a Module-kind mismatch such as module/world. Require an error diagnostic in both routes and verify no mismatched specialization is selected. Re-run the 114-test focused gate.

## 2. Invariant analysis

**Public surface:** The small immutable value API exposes constructors, kinds and canonical identities without adding unrelated lifecycle commands or configuration options. The shared template helpers provide bounded responsibilities rather than declaration-specific policy. No independent public-surface finding was established.

**Shared ownership:** Both frontend routes call `template_core.bind_formals`, `accepts_kind`, `match_pattern` and `most_specific`. Constant evaluation remains in `values.evaluator`. Context permission and alias cycle/depth guarding have shared owners in `substitution_context.py`. The inspected adapters retain representation-specific lookup and diagnostic work. P2-1 is a missing adapter validity check, not evidence requiring a replacement shared architecture.

**Immediate-substitution boundaries:** The focused tests passed for direct and alias-mediated missing members, substituted operand failures, needed defaults, unused deduced defaults, nested no-body fallback, hard nested ambiguity, hard selected non-alias body failures, recursive aliases and bad explicit caller values. Call-site inspection confirmed explicit interface frames and selected-body barriers rather than blanket exception suppression.

**Nondependent failures:** A separate in-memory attack using an alias target `Unknown` within an otherwise dependent specialization pattern produced hard errors on both routes. This attack did not establish suppression of malformed nondependent lookup.

**Identity and allocation:** Existing focused tests passed for captured values, canonical value arguments, module aliases and component aliases sharing existing allocations. The implementation retains environments in bound-member identities and uses a shared expansion guard. This review does not substitute those representative checks for Gate 3's complete identity and family matrix.

**Declaration validity:** This invariant failed on the candidate route. Generalizing collected specialization bodies to `Module | Member` did not add the matching-kind check already present in the Ref route.

## 3. Risks and next action

The complete all-family inventory, visitor exposure, broad regression groups and user documentation remain Gate 3 obligations. Existing unsupported candidate imports, inheritance, general expression bodies and structural constraints were not treated as new defects.

The next action is one bounded remediation for P2-1, followed by re-running its counterexamples and the focused gate on an exact revised tuple. HEAD remained `fd84aae759bf22d55dee448f5a94e774b1b5a663` at review completion.
