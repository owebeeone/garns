# Second correction evidence

Safety P2-2. Reject a trailing payload CR that would be lost at an LF boundary.
Replay the final bare CR after a second comment in LF input and assert a located
failure with unchanged files across the batch. Retain uniform CRLF and mixed controls.
