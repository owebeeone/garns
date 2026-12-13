# Released Taut development compiler

Status: implemented and verified, 2026-11-03; this accepts no graph redesign or production cutover.

Operator explicitly requested returning to released Taut 0.11.1 in a local virtual environment and removing the local source repository. `taut-proto==0.11.1` is installed in GARNS `.venv`; the generation tool requires that exact installed version, and the development-only requirements file pins it. Ordinary builds still consume checked-in generated records and need no compiler.

The official release tag exists. GitHub comparison confirms it is 21 commits ahead of the clean previous source pin with no commits behind. A direct installed-package probe passes typed enum member access for the metadata-colliding choices name, members and options through the case namespace, while the enum name metadata remains intact.

Generation drift checks pass both before and after checkout removal, with no generated file changes. Evidence: `/tmp/garns-taut-release-generation-check.log` and `/tmp/garns-taut-release-detached-check.log`.

GWZ detached the Taut member through its supported command. The clean standalone checkout was moved outside this workspace to a reversible temporary archive; its code/history was not deleted. The active workspace now manages GARNS only. Old reviewed tuples still name the historical Taut pin, and that history is retained. No upstream Taut code or release was modified.
