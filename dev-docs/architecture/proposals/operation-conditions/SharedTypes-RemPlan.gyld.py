"""First review merge for shared-types.gyld.py."""
from gyld import Component, model


@model
class SharedReplay(Component):
    review = """Both SharedTypes-ReviewCode.md and SharedTypes-ReviewState.md rejected 2d80e0a0e65edc5ee9b8b6a1f224561e626fb54c. Both P2-1 findings require replay through aliases. Carry an explicit lexical module reference with the variant. Code P2-2 requires separating same-path declarations by defining file. State P2-2 requires replaying the destination of an enum write against its selected type. Use existing graph references and add positive and negative controls. No grammar or dependency changes."""
