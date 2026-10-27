"""Adapt frozen candidate results to the shared compiler diagnostic contract."""

from ..diagnostics import DiagnosticFormat, DiagnosticSeverity, location, record, render


def span_location(span):
    return location(span.file, span.line, span.column, span.end_line, span.end_column)


def provenance_graph(root, extra=()):
    identities, pending, nodes = {}, [], []

    def visit(origin):
        identity = id(origin)
        if identity not in identities:
            identities[identity] = "p" + str(len(identities))
            pending.append(origin)
        return identities[identity]

    root_id = visit(root)
    for origin in extra:
        visit(origin)
    index = 0
    while index < len(pending):
        origin = pending[index]
        index += 1
        nodes.append(
            dict(
                id=identities[id(origin)],
                kind=origin.kind.value,
                label=origin.label,
                location=span_location(origin.site),
                causes=[visit(cause) for cause in origin.causes],
            )
        )
    return dict(root=root_id, nodes=nodes)


def diagnostic_records(context):
    for diagnostic in context.diagnostics:
        # Request identity matters: the same source create can be instantiated
        # repeatedly with different arguments and different rejection reasons.
        rejections = [
            r for r in context.candidate_rejections if r.request is diagnostic.origin
        ]
        candidates = [
            dict(
                label=r.signature or r.candidate.label,
                location=span_location(r.candidate.site),
                rejection_kind=r.kind.value,
                substitution_kind=(
                    r.substitution_kind.value if r.substitution_kind else None
                ),
                reason=r.reason,
                failure_location=span_location(r.failure_origin.site),
                related=[
                    dict(location=span_location(n.site), message=n.label)
                    for n in r.related
                ],
            )
            for r in rejections
        ]
        extra = list(diagnostic.related)
        for rejection in rejections:
            extra.extend(
                (rejection.candidate, rejection.failure_origin, *rejection.related)
            )
        item = record(
            diagnostic.code.value,
            diagnostic.message,
            diagnostic.origin.site.file,
            diagnostic.origin.site.line,
            diagnostic.origin.site.column,
            severity=DiagnosticSeverity(diagnostic.severity.value),
            candidates=candidates,
            related=[
                dict(location=span_location(n.site), message=n.label)
                for n in diagnostic.related
            ],
            provenance=provenance_graph(diagnostic.origin, extra),
        )
        item["location"] = span_location(diagnostic.origin.site)
        yield item


def format_creation_diagnostics(context, format=DiagnosticFormat.HUMAN):
    return render(diagnostic_records(context), format)
