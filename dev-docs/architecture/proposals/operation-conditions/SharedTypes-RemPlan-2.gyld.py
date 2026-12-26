"""Second review merge for shared-types.gyld.py."""
from gyld import Component, model


@model
class SharedErasure(Component):
    decision = """At a175e3685106945095b487dbc96e6e777a916fa6 both reviewers confirmed the original findings closed. SharedTypes-ReviewCode-2.md reported GO. SharedTypes-ReviewState-2.md P2-3 found combined erasure of qualifier and variant links accepted as structural syntax. Require evidence even when neither edge remains. Use the qualified path and the retained enum members to detect missing evidence, without guessing which alias to resolve. Exercise ordinary, package and selected rename paths and repeat both reviews."""
