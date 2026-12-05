"""Proposed boundary from selected directories to a pinned capture closure."""
from reviewer_directory_concepts import Contract, Addresses
from reviewer_directory_requirements import DirectoryInputs, SafeRepeatability
class BundleDescriptor(Contract):
    """A declared manifest identifies a root and the exact local source/annotation closure it needs."""
    proposed_fields = 'descriptor version; bundle identity; lineage/revision; entry/root; logical-module to relative-file map; annotations; declared dependency identities and expected digests'
    compatibility = 'existing GARNS manifests require an explicit adapter or descriptor; no silent reinterpretation of their formats'
    discovery = 'read only listed files; no recursive Python import, ambient sys.path lookup or network fetch'
    dependency_locations = 'caller supplies local dependency directories or an explicit local alias map; descriptor dependency identity is independent of checkout path'
    dependency_cycles = 'reject descriptor dependency cycles with the full diagnostic chain; semantic graph cycles are a different matter'
    path_policy = 'descriptor-listed files stay within each selected bundle root after symlink resolution; cross-root access only through declared dependencies'
    content_policy = 'verify bytes and annotation source fingerprints; hash a canonical descriptor/source inventory excluding machine-specific physical paths'
    addresses = Addresses[DirectoryInputs, SafeRepeatability]
class ClosureResolution(Contract):
    """Resolve declared logical modules once, without changing the identities authored by reviewers or architecture owners."""
    deduplication = 'one dependency with the same declared identity and exact content is loaded once even when several reviewer bundles cite it'
    conflict = 'same bundle identity with different content, or same logical module with different providers, is an error; no directory-order override'
    equal_module_aliases = 'allow duplicate references only to the same verified bundle/module provider, not coincidentally equal text from unrelated bundles'
    annotations = 'preserve authored keys and role annotations; report duplicate declaration identity or conflicting annotation definitions'
    namespaces = 'reviewer-local logical module and declaration keys must be unique; require a reviewer namespace, do not silently rewrite keys or imports'
    before_capture = 'assemble one explicit source/annotation closure, checking budgets, missing files, hashes and dependency revisions first'
    addresses = Addresses[DirectoryInputs, SafeRepeatability]
class DirectoryDiagnostics(Contract):
    """Translate capture failures back to selected directories and files without obscuring original error details."""
    output = 'machine code plus readable summary, bundle and logical module, relative file/line/column, import/dependency chain and offending identity'
    failure_classes = 'missing manifest/file/dependency; unsupported descriptor; traversal; stale target; conflicting provider; bad annotation; unsupported syntax; unresolved relation target; resource limit'
    publication = 'nonzero result and no success receipt on failure; write no input files; output to a separately chosen destination with explicit overwrite policy'
    qualification = 'structural validity is not architectural correctness or acceptance of a GO verdict'
    addresses = Addresses[SafeRepeatability]
