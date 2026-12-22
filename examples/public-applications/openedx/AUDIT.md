# Open edX source and translation audit

The declared source profile is closed through static inspection: pinned production platform roots,
LMS/CMS installed applications plus djangoapp entrypoints, shipped model modules, XBlock field
owners and exact installed dependency persistence contributions. `inventory.discovery.complete`
records this bounded source closure. It does not assert execution of arbitrary runtime plugins,
user-installed XBlocks, every possible deployment override or all imperative business methods.

Source evidence includes 61 public repository/release references and 56 exact release archives.
Registration hooks, HistoricalRecords, inherited history, explicit registration, role metaclasses,
MPTT fields and implicit association tables were reconstructed without executing upstream code.
The selected framework profile excludes uninstalled DRF authtoken/JWT blacklist, unrelated Django
contrib applications and upstream test/mock apps. Every consulted source file has a hash; license
and release evidence remain in the inventory. Source dependencies were not changed or installed.

The inventory contains 766 entries, 6,453 fields, 5,121 constraints and 1,374 recoverable
boundaries.
The entries include 580 Django declarations, 75 scoped XBlock payloads, 18 implicit associations,
52 directly generated histories, two inherited histories and one registered history. Remaining
entries are Mongo/GridFS envelopes, decoded values, provider shapes and migration projections.
openedx-forum is a locally installed LMS plugin: models.py reexports its MySQL model declarations;
the default API path is in-process. Its twelve tables are selected alongside platform tables.
Legacy forum Mongo is used for migration and cleanup; its input projections do not claim complete
ownership of the external cs_comments_service schema.

Source fields preserve inherited/implicit provenance, physical column names, default generation,
nullability, blank validation, target identities, inverses and deletion locus. Concrete parent
links, source parent_link declarations, compound logical uniqueness and abstract Meta inheritance
were reconciled. Choice/validator intents are not silently imposed as database checks. Native
stored VARCHAR bounds and 882 MySQL signed/unsigned integer ranges bind actual row fields; SQLite
affinity exceptions are recorded.
Callable UUID/clock defaults are invoked host methods, not pure or application-lifetime constants.

Generic Django/XBlock field signatures retain native values, transport values and typed failures;
actual source hook loci and effective constructor settings are inventoried. Known payloads use
explicit shapes rather than generic JSON substitutes. Arbitrary source JSON remains recursively
JSON. BSON ordering, path pair codecs, calendar dates, DecimalValidator digit/exponent inputs and
XBlock scope/null/default behavior retain separate source semantics. No runtime is implemented.

A per-app topological static migration reduction covers 1,342 files across 136 selected apps.
It descends SeparateDatabaseAndState state operations and retains historical RunSQL/RunPython
and vendor-operation factories separately. There are zero unmatched current models, field-name
mismatches, dependency cycles or unhandled operation forms. This compares current source state;
it does not claim database migration execution or equivalence across every deployment history.

All 6,453 field mappings and 5,121 constraint mappings have exact source-key accounting. That historical assessment did not inspect field-provider declaration bindings; see
`REWRITE_FINDINGS.md` for gaps discovered during the rewrite. The 1,558 remaining native-expression gaps comprise
1,385 physical index entries and 173 physical collation entries. GARNS has no native physical
index/access-method or vendor column-collation declaration. Logical keys, uniqueness and domains
are authored separately, so these gaps do not replace supported logical constraints.

The selected worlds contain 614 canonical resources. Independent semantic traversal of each
selected row's nominal foreign-key type checks 672 references against actual selected resource
identities, with zero family mismatches. Scalar source references with db_constraint=False do not
claim a nominal database foreign-key guarantee. Mapping selection and world reachability also
pass the shared source accounting checker.

Before the syntax rewrite, strict frontend admission passed 106 files with zero diagnostics and zero dependent
obligations. This historical result does not verify the rewritten files. The final changed-source CLI run completed in 108.43 seconds with a configured parse
cache.
A prior mixed-cache run took 6.26 seconds and warm runs were about four seconds. These are
observed cached or changed-source timings, not a fully uncached benchmark. Source discovery and
backend correctness
are assessed separately from compiler admission. Compact validation evidence records source hashes.

One source behavior finding remains outside the authored corpus: forum create assigns a datetime
object into endorsement JSONField while update writes str(timezone.now()). Static analysis of the
default JSON encoder indicates the create path can reject that value. The inventory retains both
loci and typed provider rejection; no silent conversion or upstream fix is introduced. This does
not block schema translation. An upstream serialization consistency review is a separate proposal.

The retained learning slice describes course caches, enrollment reads/mutations, learner module
state, certificate reads and a certificate-generation host task. Enrollment course references do
not invent a CourseOverview FK; StudentModule learning context can be a library; unenrollment
changes active state. Host code owns authentication, signals, transaction behavior and access
checks. Expanded recoverable contracts are a source catalogue, not every imperative workflow.

The rewrite found and corrected 2,220 baseline field-provider file/module references that
pointed to a different file from the original profile declaration. Another 1,134 field
entries referenced 196 profile IDs that had no declaration; these now carry explicit
provider-binding gaps with original IDs and source receivers. A separate local reference
check found declarations for all 5,028 remaining modeled provider entries. The shared
checker historically did not validate these field-provider records; see
`REWRITE_FINDINGS.md` for the evidence and limits of this reconciliation.

After the rewrite and line wrapping, strict frontend admission passed for 106 files with
zero diagnostics and zero dependent obligations. The strengthened selected inventory
check passed for 766 entries, 6,453 fields and 5,121 constraints; it checked 614 selected
resources and 674 canonical identity references. It records 1,134 fields with provider
binding gaps and 1,558 constraints with physical-schema gaps. Both checks are static;
they do not execute the application or providers.

Following the source-backed clock and UUID default consolidation, the strict frontend
and strengthened selected inventory checks both passed again with the same counts and no
diagnostics. Default calls retain invocation-time evaluation; lifecycle assignments and
all documented provider and physical-schema gaps remain explicit.

## Stored default callback results

The seven declarations below describe values supplied to the stored fields.
Field optionality, invocation sites and provider ownership stay unchanged.
The source pins are in `inventory.json`.

- In edx-enterprise 8.17.0, `enterprise/models.py` lines 3010–3014 use
  `json_serialized_course_modes`. In `enterprise/constants.py` lines 59–81 and
  217–221 this returns an ordered list of string constants. Both the current and
  historical catalogue defaults therefore return `list[Text]`.
- The historical customer defaults for site and customer type retain
  `optional[StoredMySQLAutoField]`. The factories in `enterprise/models.py`
  lines 173–191 return the IDs of Site and EnterpriseCustomerType, both modeled
  with that AutoField range in this MySQL profile. The historical fields
  allow absence. The live foreign keys retain their resource identities.
- In edx-platform, `lms/djangoapps/certificates/models.py` lines 212–214 and
  1173–1177 select the five-character honor mode within the 125-character
  limit. The mode default returns `optional[Valid_CertificateTemplate_mode_Length]`.
- In `openedx/core/djangoapps/content/block_structure/config/models.py`
  lines 16–24, the version count and timeout default to 5 and 86,400 seconds
  respectively. Both fit `optional[StoredMySQLIntegerField]`.

These source checks establish the declared result domains for this profile.
They do not execute providers or establish current whole-application acceptance.
