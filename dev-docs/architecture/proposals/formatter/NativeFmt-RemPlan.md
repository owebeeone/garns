# Formatter implementation correction evidence

| Finding | Disposition | Regression |
|---|---|---|
| Code P2-1 | Visit direct default modifier regardless of position | modifiers_and_leading_spaces checks both orders |
| Code P2-2 | Require content before a separator | modifiers_and_leading_spaces retains leading padding |
| State P1-1 | Disputed. Original _read(path) uses the empty path and fails before any job is created. Direct POSIX probe returned 2 with sentinel unchanged. Use an explicit None check to remove label ambiguity. | test_empty_name_is_not_stdin |
| State P2-1 | Compare staged and current identities on interruption across the replacement loop | test_interrupt_during_second_rename before and after replacement |
