"""Backend Host API | Draft review and evidence"""
from gyld import Component, model


@model
class HostReview(Component):
    status = """Accepted for requirements discussion only at GARNS
e8b9b2938e3efeba7f19f85336c47928e75d9fa5 and GWZ
40da6474a200bf4760eca6f6c58307fa6673f4ef. Host-ReviewConsistency.md
and Host-ReviewSafety.md independently returned GO for requirements.gyld.py.
One round, no blocking defects, no remediation rounds. Two distinct P3
observations. Gyld capture, 13 ordered IDs, five scenarios, references
and committed content verified. No interface freeze or runtime approval.
Leave Phase 6 with its owner."""

    consistency = """Consistency P3-1. Reproduced with the installed native
build from f20e364, wheel SHA256
200140375ce6ea6f9018db0db77e50a53230d4de081326391ff968c188923e1d.
Use this synthetic source as one document at /virtual/length.garns.
module Data {public intent Tiny: Text requires length($)<=6
public record R {id:Integer x:Text s:Tiny default x + "ABC"}
public resource Rows of R {identity(id) supplied}}
world W {public create Data as data} create W as w build mainBuild {world w}

With p the Path and doc = garns.parse_document(source, str(p)), use
d = garns._snapshot.snapshots({str(p): doc}). Both d.check() and
d.analyze(str(p)) reported complete. Searching d.checked_graph(str(p)).to_json()
for ABC returned false. On garns.resolved_graph.from_documents({p: doc}, p)
take world('W').find(('data','Tiny')).requires. Applying the PostgreSQL
probe expressions.lower_expression to its only element with validation_input='s'
returned (char_length("s") <= 6::numeric). The rule can be lowered, while the
default text was absent from that JSON. No live write attempted."""

    safety = """Safety P3-1. Carry this clarification into BH13 design.
Redact bound values and credentials from every outward error, including
nested causes, driver details and cleanup attachments. Extend scenario E
with separate synthetic markers in the primary driver and cleanup failures.
Check both categories survive and neither marker appears in errors, logs,
traces or metrics. Also test late acquisition after cancellation and ensure
the lease is accounted for and quarantined until settled. These are future
runtime tests. No runtime was built or exercised in this review."""
