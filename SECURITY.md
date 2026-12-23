# Security policy

## Reporting a vulnerability

Please report it **privately**, not in a public issue.

Go to the **Security** tab of this repository, choose **Report a vulnerability**, and fill in the form. Only you and the maintainer can see the report.

Can't use the form (for example in a private repository)? Write to hello@ludalunizz.com instead, with "Security" in the subject.

Please include:

- what happens and why you think it is a security problem,
- the steps to reproduce it,
- the numericaltopo2d version (the commit or release) and your system.

You will get an acknowledgement as soon as I see the report. For a verified problem I aim to have a fix released within about 90 days, and I will tell you if it will take longer. If you want to be credited in the release notes, say so.

## Supported versions

Only the latest release (or the latest `main`, while there is no release) gets security fixes.

## What is in scope

numericaltopo2d is a pure computation library: it reads no files, opens no network connections and runs no other programs. In scope: a crash (panic, abort) or unbounded memory or time on a `Problem` that `Problem::check` accepts, and any `unsafe` (the crate forbids it).

## What is not a vulnerability by itself

- Large grids take time and memory in proportion to their size; `Problem::check` caps a grid at 250,000 cells, and the caller decides the iteration count.
- Results that are physically poor (an unconverged solve, a design that does not meet a stress limit) are reported in the output (`converged`, `stress_ratio`), not refused.

## Disclosure

Please give me the time above before you publish details. When a fix is released I will publish a GitHub security advisory that names the affected versions.
