# Development information

**The authored Gyld records in [architecture/](architecture/) are canonical for
captured requirements, architecture, decisions, boundaries and development status.**
The root workspace [AGENTS.md](../../AGENTS.md) establishes this policy.
This README is navigation, not a separate architectural specification.

Start with the relevant Gyld entry point:

- [GARNS, YIDL and Astichi experiments](GarnsYidlAstichi.md) and their
  [Gyld findings](architecture/probes/self-representation/findings.gyld.py).
- [Adopted capture practice](architecture/capture/garns.gyld.py).
- [Captured requirements, decisions, evidence and open questions](architecture/current/capture/current.gyld.py).
- [Draft Architecture One](architecture/draft-architecture-one/architecture.gyld.py)
  and its [proposal status](architecture/draft-architecture-one/proposal.gyld.py).

Authority follows each record's provenance, scope, lifecycle and explicit owner
ruling. **Draft Architecture One is unapproved and carries no implementation
authority.** A possibility, recommendation or successful structural check is not
an owner decision. Missing coverage remains a gap, not permission to invent or
discard requirements.

Record new decision-relevant knowledge in small linked Gyld subjects. Markdown
and tables may provide navigation, evidence or generated views; they must not
become competing authored plans.

Historical drafts, plans, review rounds, acceptance records and logs are preserved
under [history/](history/). Their contents were not rewritten. Historical references
may retain their original paths; no reference-repair project is implied.

The remaining [CST contract](LALR-CST-Contract.md), [test-suite guide](TestSuiteGroups.md)
and [executable examples](examples/) are supporting references and fixtures.
