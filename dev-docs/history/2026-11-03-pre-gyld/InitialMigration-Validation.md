# Initial migration validation evidence

Date: 28 October 2026. Accepted code tuple is recorded in InitialMigration-Verdict.md.

| Run | Result | Boundary |
| --- | --- | --- |
| Full discovery, Python 3.12.12 | 380 passed, 923.617 seconds | Started on initial implementation before local row-factory/test correction |
| Focused migrations, Python 3.12.12 | 29 passed | Corrected accepted code; independently repeated by both reviewers |
| Focused migrations, Python 3.11.16 | 29 run, 28 passed, 1 skipped | Corrected accepted code; independently repeated by Code reviewer |

Full discovery command from GARNS member root:

```sh
PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=.:tests /tmp/garns-relationship-check-env/bin/python -m unittest discover -s tests -q
```

Final focused command replaces `discover -s tests` with `tests/test_migrations.py`.
Python 3.11 reused existing pure-Python Lark via the additional import path
`/tmp/garns-relationship-check-env/lib/python3.12/site-packages`; no dependencies
or repository dependency declarations were installed or changed. Its interpreter
was `/Users/owebeeone/.asdf/installs/python/3.11.16/bin/python3.11`.
The skipped test uses Python 3.12's autocommit keyword. Both versions exercise
explicit SQL transactions; Python 3.11 additionally exercises isolation_level=None.

The first Python 3.11 attempt lacked Lark. Reusing the installed pure-Python
dependency resolved import without source changes. That run then exposed test
assumptions about unsafe pragmas: its SQLite build refuses enabling writable_schema
and journal_mode OFF. Tests now respect an unavailable unsafe setting and exercise
MEMORY journal rejection instead. These were test portability corrections, not
changes to the executor's durability admission.

Tests use temporary synthetic on-disk SQLite databases. No production database,
private schema, dependency or external service was mutated. Reviews additionally
describe independent crash/exception probes; those are not added to test counts.
The pre-existing module_policies.py edit stayed present and excluded from commits.
No full-suite rerun or test-count addition across overlapping runs is claimed.

Before filing final evidence, all accepted implementation/document SHA-256 values
in InitialMigration-AcceptedContent.json were rechecked against disk and matched.
