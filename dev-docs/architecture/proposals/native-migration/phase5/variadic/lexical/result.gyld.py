"""Focused follow-up to ../verdict.gyld.py Ledger.blocker and ../result.gyld.py."""
from gyld import Component, model, use


class Authority(Component):
    owner = 'After 30670ce the owner explicitly requested the remaining P2 fix, preserving enclosing module bindings across nested selection, regression tests for both reviewer examples, local commits and a new review loop before proceeding.'
    scope = 'Rust engine projection, corresponding tests and decision and review records only. Parser, backend, dependencies, historical evidence, unrelated parity and performance work and Phase 6 remain outside this change.'


class Correction(Component):
    problem = 'Code P2-6 and State P2-5 in ../Variadic-ReviewCode-4.md and ../Variadic-ReviewState-4.md. Inherited nested modules retained directly captured packs but discarded module formals containing them. Both sources collapsed two distinct diagnostics to column 80.'
    choice = 'Use the same merge for ordinary and inherited module selection. Keep local bindings first, then retain all unshadowed enclosing inputs including their child views. Keep the existing semantic projection and cached member key.'
    checks = 'test_inherited_lexical_module_keeps_enclosing_actual failed on both original examples before correction. Require 220 and 246 for the alias and 224 and 248 for the member, with ordered Ys and Xs forwarding sites, both request orders, live and imported graphs, library reporting and direct controls. Draft pending independent review in verdict.gyld.py.'


@model
class LexicalResult(Component):
    authority = use(Authority)
    correction = use(Correction)
