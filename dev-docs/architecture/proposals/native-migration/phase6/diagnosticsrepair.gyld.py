"""Phase 6 | First review follow-up to diagnostics.gyld.py"""
from gyld import Component, model, use


class Correction(Component):
    basis = """Diagnostics-ReviewCode.md and Diagnostics-ReviewState.md held the candidate for five distinct problems. Diagnostics-RemPlan-1.md scopes the correction to the same native components, regression tests and evidence. Retain independent diagnostics through guards and nested groups, trace forwarding across aliases, preserve mixed mutation failures and recognize visible shared providers through inheritance."""
    limitation = """826 previously blamed a structural label. Suppress secondary label lookup after an invalid field type. Separately, valid ordinary structural operation inputs can still incorrectly report a label as an unresolved name. A follow-up should design the general carrier path and verify accepted controls before lifting that restriction. This predates the correction and does not block the scoped diagnostics review. No authorization here to expand the runtime or replace tests."""


@model
class DiagnosticsRepair(Component):
    correction = use(Correction)
