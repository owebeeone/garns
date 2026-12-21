"""PublicParity review ledger for parity.gyld.py."""
from gyld import Component, model, use


class Verdict(Component):
    status = 'Accepted for the scoped declaration and explicit read increment at GARNS 5b97f9e82f4f3185fd0685523fd4c837710a1aa8 and GWZ 4e627d148cae705156373a7f7eb8ecee01e847f1 only. No phase approval.'
    review = 'From 047f80f and 161c51a to b7eeb82 and 369037d, PublicParity-ReviewCode.md and PublicParity-ReviewState.md both NO-GO. Shared P2-1 shadowing and P2-2 unsupported calls plus Code P2-3 redirected resource. PublicParity-RemPlan.md merged one correction. PublicParity-ReviewCode-2.md and PublicParity-ReviewState-2.md both GO with original reproductions and intact imports. All three closed locally. No architectural change.'
    verification = 'Compared modified native and test files against isolated build inputs. Locked offline release wheel with CPython 3.13, 201 installed tests with Python semantics and Lark blocked, 1181 unit tests, release resolver tests 446 plus a filtered inner rerun. Included the 22 graph fixtures. No change to historical tests. Separate reader gates still fail 26 of 26. Nine query diagnostics now explicitly unsupported rather than type errors. Totals and comparison counts in parity.gyld.py unchanged.'
    remaining = 'Calls such as length in read clauses are explicitly unsupported until callable publication and import agree. Parameter-shadowed receiver failed E_MEMBER under Python too. Queries with implicit fields, qualified members, callbacks, compound constants, guards and the other stated limits still require separate compatibility work. Existing public remote is unsuitable for private history under the repository push guard. No push or release.'


@model
class PublicParityVerdict(Component):
    verdict = use(Verdict)
