"""Bounded first-demand paths for the eight Switch depth witnesses.

B is an alias body, S selection, R a new ordinary reference, F a new
expected-type reference. Zero-cost adapters and completed hits are omitted.
See the charge derivations in remaining.gyld.py. No source-step conversion.
"""
from review import require
from semantic_terms import INT, alias, constant, context


def trace(i, budget):
    if i in (503, 504):
        # Descend Walk from 8 to 1. The first nonzero leaf demands
        # Need's default and then the alias chain D0.V ... D12.V.
        return ("BRR" * 8 + "SF" + "B" * 13 + "R")[:budget]
    if i in (726, 727, 728, 729):
        # Entering through Pick adds selection and its default reference.
        prefix = "SR" if i in (728, 729) else ""
        stride = "SRR"
    else:
        require(i in (766, 767), i)
        prefix, stride = "", "SR"
    # The increment visits FFRR in Loop and FFR in Step (guard read).
    # Stop at the first level that can exhaust the budget doing so.
    path = prefix
    while len(path) + len(stride) + 1 < budget:
        path += stride
    return (path + ("FFRR" if stride == "SRR" else "FFR"))[:budget]


def limits(i, src, budget):
    require(budget in (32, 31) if i == 503 else budget in (39, 40) if i == 504
            else budget in (63, 64), (i, budget))
    path = trace(i, budget)
    if i in (503, 504):
        # Each alias body visits the next written RHS. The last ordinary
        # reference reads the same literal as the final body.
        default = path.index("F") + 1
        j = path[default:budget].count("B") - 1
        anchor = f"D{j} {{ public alias V = |" + (f"D{j+1}.V" if j < 12 else "1")
        primary = src.symbol("Walk", "|module Walk[value")
        n = src.param("Walk.N", "Walk[|value N")
        outer = context(primary, (n, constant(4)))
        chosen = src.symbol("Walk", "|specialize[value N:Integer] module Walk")
        k = src.param("Walk.N", "specialize[|value N:Integer] module Walk")
        env = context(chosen, (k, constant(4)), parent=outer)
        body = src.name("Walk.R", "|alias R = Walk")
        # With four Walk frames the same default path costs twelve less.
        require(budget > 40 - 12, budget)
        total = sum(n == 1 for n in range(1, 5))
        return dict(A=src.error("ALIAS_LIMIT", anchor), B=alias(body, env, constant(total)))
    # The first two form requests and the ordinary increment reference
    # use the argument site. Only the next ordinary read enters its type.
    offset = budget - path.index("F") - 1
    anchor = ("[|N + 1]", "[|N + 1]", "[|N + 1]", "Loop[value N:|Integer")[offset]
    return dict(A=src.error("ALIAS_LIMIT", anchor), Good=INT)
