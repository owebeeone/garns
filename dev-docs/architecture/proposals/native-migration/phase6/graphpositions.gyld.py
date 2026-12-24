"""Phase 6 | Respond to GraphClose-ReviewCode-3.md and GraphClose-ReviewState-3.md."""
from gyld import Component, model, use


class Positions(Component):
    scope = """Both reviewers classified the positional issue as a local correction to graphbinding.gyld.py. Declaration-local parameters occupy argument positions, captured outer parameters do not. Use retained ownership and authored coordinates to recover order independently of serialized binding order."""
    evidence = """Thirteen focused tests pass. A nested creation capturing an outer type round-trips and exchanging formal references while redirecting the resource is rejected. Full suite and independent review pending."""


@model
class GraphPositions(Component):
    positions = use(Positions)
