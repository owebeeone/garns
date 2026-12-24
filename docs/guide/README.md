# GARNS user guide

GARNS is a typed configuration language. Describe what a system accepts, combine settings and check them before handing them to the program that uses them. Start with one retry limit. The same ideas let you share a network profile across devices or define a library of database options.

**[Check your first configuration →](01-first.md)** · [Choose a tool](reference.md) · [Fix an error](errors.md)

## Choose a path

Run commands from the directory containing `garns/__main__.py` and `requirements-module-model.txt`. Each chapter links to a complete starting file. You can join either path after setup. No example needs a running service, a router or a database.

| Start | What you will learn |
|---|---|
| [1 · Check one setting](01-first.md) | Install the checker, set a retry limit and fix a typo. |
| [2 · Reuse a definition](02-settings.md) | Give development and production different values. Find a type error. |

### A · General configuration

| Task | What changes | What stays the same |
|---|---|---|
| [3 · Start an application](03-startup.md) | Timeout and logging defaults | The client definition shared by both environments |
| [4 · Describe a fleet](04-fleet.md) | The port used by two front ends | The worker’s concurrency |
| [5 · Share Wi-Fi settings](05-wifi.md) | One network name on two access points | The guest network and each device’s location |

### B · Database configuration

Database modelling is the main specialization covered here. Begin with a single collection, then use the language itself to define new configuration options.

| Task | What you will learn |
|---|---|
| [6 · Check a database schema](06-schema.md) | Separate the shape of a book from the collection that owns it. |
| [7 · Connect records and describe reads](07-reads.md) | Represent two copies of one title, and look up books by title. |
| [8 · Assemble an application](08-worlds.md) | Check whether two desks use the same catalogue. |
| [9 · Extend a configuration library](09-options.md) | Accept a variable number of options and reject conflicting choices. |

### For both paths

[10 · Read results from a program](10-automation.md) covers structured errors, selected graph results and automation. Use the [language and command reference](reference.md) for a quick lookup.

**Which setup do I need?** The [first chapter](01-first.md) installs the compiler and graph reader for all ten chapters. [Verify the installation](native.md) before reading selected values.

## Find a task

[Preview formatting](../formatter.md) · [Change a timeout](03-startup.md) · [Follow an import and select a role](04-fleet.md) · [Rename a shared network](05-wifi.md) · [Add a field](06-schema.md) · [Share a component](08-worlds.md) · [Resolve a pack](09-options.md) · [Fix an ambiguous name](errors.md) · [Check a project in CI](10-automation.md)

## How to use the exercises

The files under [examples/guide](../../examples/guide/) are independent stages. Use the commands as printed, change one thing, then undo that edit before continuing. The [example checks](../../tools/check_guide.py) use temporary copies for the exercises. None of these commands provisions resources, distributes settings or changes a database.

This guide covers the source checkout. Examples were checked on macOS with Python 3.13. Windows and Linux have not been verified here. The Windows setup commands use PowerShell.
