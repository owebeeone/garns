"""Phase 6 | Follow-up to retirement.gyld.py."""
from gyld import Component, model, use


class Repair(Component):
    review = """Retirement-ReviewCode.md and Retirement-ReviewState.md found two distinct tooling regressions. Retirement-RemPlan.md records closure criteria. The owner scope is unchanged. No compiler or package changes in this revision."""
    discovery = """An aggregate selection can be satisfied by either process. The isolated child loads the pinned discovery helper. Allow empty discovery only after a real current match, propagate errors independently. Exercise combined listing and execution for each direction, both and neither, including missing history and archived failure controls. Actual patterns matched 9 current, 10 archived, 4 archived and 15 combined tests respectively. Neither returned status 2."""
    comparison = """The reference dump command is retired. Require the engine argument explicitly in both the CLI and helper and accept only Rust. Preserve existing destination bytes if omitted or Python is requested. Verify an explicit native replay resolves Demo."""


@model
class RetirementRepair(Component):
    review = use(Repair)
