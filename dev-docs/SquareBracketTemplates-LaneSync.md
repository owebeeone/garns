# Square-bracket templates — lane synchronization

Accepted root checkpoint imported into both GWZ local clones:
member 3393b85b77d08e411c92b6b46f49df64430a0e50 (reviewed implementation
0513a12a17b341a88f3c9122886b7c6d92f31bed plus accepted evidence).

| Clone | Member after merge and lane-only documentation update | Workspace |
| --- | --- | --- |
| lowering | 3a5434928c3f0af9a41f2025413fcec5040567ce | 3dcec6a5078a21d8f741206cad4cc507ce9e2623 |
| variadic | 196e0ec28fa766731a04ba6e0e096f56d5460b3e | 0b87ae05347c85983d2203a80eba0fc83488996a |

GWZ coordinated family merges completed without conflicts. Compiler, native
source/table, tests and tools in each clone compare identically to the accepted
root checkpoint. Independent migration-planning documents in lowering and the
variadic implementation plan were retained. Lane-only active hint/variadic
examples were converted to the selected square syntax and committed separately.
Filed historical reviews were not rewritten.

The lowering AGENTS.md local principle was saved in the exact coordinated stash
stash_unix_ms_1793361846478 before its merge and restored afterward. It remains
the sole uncommitted lowering edit, intentionally left for the operator's commit.
The variadic clone is clean. No unrelated stash was applied or dropped.

The matching CPython 3.13 Windows native wheel from the root build was installed
in each clone's own .venv. Both clones independently passed the complete
test_square_bracket*.py selection: 12 methods, including both parser engines.
No compiler edits were introduced by these lane merges/documentation commits.

Final root verification: 781-test unit suite OK, one existing skip; independent
Code/State GO after two bounded correction rounds; 201-file exact parser parity;
12/13 public semantic and inventory checks, with only the disclosed TenantMind
runtime-to-constant baseline failure remaining. No live database was changed.
No upstream push was requested or performed for this switch.
