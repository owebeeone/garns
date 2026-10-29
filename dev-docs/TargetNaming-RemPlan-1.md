# Target naming — documentation correction

The owner full regression discovered OC-1 after both independent initial reviews
returned GO: the existing template acceptance test concatenates all GARNS fences
in TEMPLATES.md. The new target-naming examples depended on Accounts, Tag, prefix
and Name definitions supplied by a separately linked illustrative library, so
the extracted program produced E_NAME for Accounts and Name.

Disposition: make these examples self-contained by including their ordinary
module definitions. No grammar, API, binding implementation or test expectations
change. This is a documentation correction, not a new architectural root cause.

Closure: rerun test_template_acceptance and the full unit suite including the
nine new target-naming tests; both independent reviewers check the corrected
examples and unchanged source range. Retain original review reports verbatim and
file closure reports separately. Accepted target naming/migration boundaries do
not change. One correction round, zero review-origin findings.
