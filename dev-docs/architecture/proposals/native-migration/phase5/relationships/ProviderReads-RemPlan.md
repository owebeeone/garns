# Provider read review correction

Code and State P2-1 at 5795e19 agree. Selected calls can run before declaration traversal. Register the read idempotently before attaching the provider. Exercise both modes with two equal-argument creations inside a selected world, preserving the open declaration and distinct instance IDs.
