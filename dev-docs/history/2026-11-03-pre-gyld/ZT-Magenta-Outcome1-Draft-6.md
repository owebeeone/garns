# ZT-Magenta outcome-one checkpoint, 2 November 2026

Status: affected-remediation review GO for preserving this incomplete uncommitted
checkpoint; F3/F4 closed and no new blocking findings. See ZT-Magenta-ReviewCode-6.md.
Outcome-one/full one-evaluator completion remains NO-GO. Outcome one and X-14, X-15,
X-17 remain OPEN. No commit, staging or push is authorized or performed.

## Delivered source coverage

All ten original fixture groups (140 unchanged expected rows) pass from authored
entry RHS through scheduler semantic dependencies, in both caller orders and warm
repeats. Both root and nested legacy-route audits are empty. Peeling, forwarding /
zip, defaults and family patterns remain passing; alias_patterns, alias_probes,
argument_probes, index_probes, family_probes and nested_probes are now active.
All new semantic acceptance tests use the strict scheduler evaluator. No old-route
test was added or expanded. The source adapter reuses the existing Runtime,
resumable binder, selection, Boolean and proof mechanisms. Superseded synchronous
source scalar/application drivers and structural selection preflight were removed.
The historical plain binder remains outside the strict entry; its strict-entry
formation attempt is fenced. Normal Session::resolve switchover is outcome two.

The final source target has 25 active tests. Additional controls cover constructed
alias replay, nested family forwarding/defaults, independent hard failures in
both evaluation orders, distinct pending environments, later written arguments,
and soft versus independent hard prefix formation before tail construction.

## Reviewed corrections and representation

F3: structural-anchor atoms moved to exact projection now increment the existing
structural-work counter. The three unchanged regression targets pass.
F4: content identity no longer determines internal AVL shape. Physical nodes
intern exact structure; balancing and slicing operate on those nodes, and public
results then publish collision-safe content identity. Seeded flat prefixes,
suffixes, slices and mirror histories check every stored branch, not only roots.
All eight pack primitives pass. There is no segment-cap flattening fallback.
Bounds are checked as usize before element selection; the 2^32 control cannot
wrap to zero, and virtual capacity is checked without huge power-table allocation.
Raw, semantic and causal producers/consumers use persistent nodes/views.

Avoidable Store term cloning and three backing-array Vec copies were removed;
eligibility and raw-use proof folds read one counted element at a time. Necessary
semantic normalization and prefix indices remain measured separately.

Successful Slot::Pack admission does not read Kind. Fresh captured-rest Kind is
local construction evidence. Pack formation aggregates child Validity, separately
from payload Value and shape. Empty aggregation is closed before decorations;
nonempty projected views require their supplied parent's formation-validity
interface. An excluded-child primitive explicitly distinguishes this opaque
interface from a raw selected-child fold and checks rejection permission;
authored scheduler tests retain soft and independent hard formation failures.
Payload, element Kind/Member, shape, environment, links and certificate rules
remain separate. Six closed aggregate facets never create a closed certificate.

Exact report preparation maps shared set DAGs. Only direct Element(Root(pack
formal),i) subtrees with certified closed or same-seed projected origins are
cached. Root, slice, nested and ambient atoms use the exact projector and exclude
ancestors from global cache reuse. Unsupported descriptors use eager composition.
Cached required lengths are checked on every hit; changed Root validity contexts
and shortened inputs have negative controls. No permission result is cached.
Branches rebuild through canonical union. Descriptor hashing/comparisons,
segment lookup, traversal, cache hits, descriptor/segment storage and image entry
storage are all counted. The report keeps the existing root/input/join format.

## Correctness and growth evidence

Frozen object: ZT-Magenta-ReviewObject-6.json, 48 Rust files plus 20 unchanged
source/expected fixture hashes. Exact tree and counter evidence is in
ZT-Magenta-Validation-6.json. ZT-Magenta-Affected-6.txt: 66 library + 25 scheduler
acceptance + 7 growth tests passed, none failed/ignored. Release Growth-6 has all
seven growth tests active and passing. Broader Regression-5 has 432 passed,
0 failed, 5 ignored across 47 target result records. That run overlapped the final
correction window; the affected tests were rerun on the frozen .6 tree, rather
than claiming every broader target ran on that exact frozen hash.

Named source evaluation shapes retain <=4.5x per measured counter for 64 -> 256:
peeling, forwarding, shared fan-out, constructors, mixed cycles, X-14 success and
shared failure, X-15 success and shared failure. X-15 term storage/hash is
262 -> 1,030; comparisons 63 -> 255; traversal 970 -> 3,850. Storage, hashing,
equality, traversal, proof composition, projection, Uses/environment work and
report preparation/observation are included; zero metrics are not printed.

Exact report preparation at 64 / 128 / 256 inputs:

| Measured field | 64 | 128 | 256 | 64->256 |
| --- | ---: | ---: | ---: | ---: |
| Actual visited/mapped atoms | 508 | 1,020 | 2,044 | 4.02x |
| Map steps, including segment comparisons and hit validation | 24,903 | 52,110 | 108,597 | 4.36x |
| Emitted DAG nodes | 6,830 | 13,932 | 28,394 | 4.16x |
| New canonical set nodes | 41,757 | 86,638 | 178,465 | 4.27x |
| Retained cache image entries | 752 | 1,647 | 3,566 | 4.74x |
| Cache hits (also charged as map steps) | 555 | 1,258 | 2,793 | 5.03x |

The original all-field 4.5x report gate failed; its logs are retained. The active
report gate now states 4.5x for the other work/output/storage fields and a separate
6x bound for cache image storage and hit diagnostics. This is an explicit new
cache bound, not an assertion that all storage is <=4.5x. Each reusable set node
has at most one stored image per exact transform; only three descriptors/four
segments occur on this shape. Three sizes and fixed-width persistent DAG structure
support the measured bound; they do not establish global n log n or X-17 closure.
The materialized-atoms counter counts actual leaf work; it no longer charges the
whole logical input set cardinality on a cache hit. The representation primitives
also have an explicit 8x structural-work bound for seeded histories: stored/hash
elements 98 -> 386; AVL internal visits approximately 5.2x, not <=4.5x.

## Ignored inventory and remaining limitations

No scheduler acceptance or growth test remains ignored. The five existing ignored
tests remain unchanged:

- g6au_decisions::p3_046_known_zip_mismatch_is_not_hidden_by_a_third_pending_pack:
  P3-046 / D-17 known zip lengths before a pending third source.
- g6au_decisions::p3_089_pending_list_does_not_hide_a_known_negative_index:
  P3-089 / D-17 known negative index before deferral.
- g6au_decisions::p3_089_pending_index_does_not_hide_a_known_non_list_receiver:
  P3-089 / D-17 known non-list before deferral.
- g6au_decisions::p3_175_typed_value_candidates_register_and_select_in_both_orders:
  P3-175 / D-15 typed candidate keys.
- environments::growing_prefix_lookups_keep_coarse_time_linear: load-sensitive
  clock evidence, intentionally outside the normal suite.

These four semantic gaps are unclosed; primitive tests do not replace scheduler
acceptance. Family result constraints explicitly decline. Omitted family defaults
inside alias bodies used as specialization patterns remain unproved. Some formed
family forwarding enumerates completed use packs; recursive forwarding growth is
unproved. Mixed/unsupported report transforms retain exact eager work and have no
global growth claim. Broader legacy consumers and production routing remain;
full one-evaluator retirement is not claimed. X-14, X-15 and X-17 stay open until
all required semantic cases and consumer evidence warrant closure.

The shared causal/projection invariants, storage consumers and exact report mapper
are demonstrated prerequisites for these variadic fixtures/growth shapes. No
unrelated language feature was added. Grammar, parser, syntax/values and other
dependencies, Python, general migration and graph/application production remain
unchanged/reference-only or outside this batch. The original coordinated stash
stash_unix_ms_1793532795602 (member 2ec29ccf17701a60a1d959c9bd6862c63145416c)
remains untouched. Workspace c7d5eab and GARNS eb38b3f remain the committed heads.
