# Contributing

Issues and pull requests are welcome. This file is the setup and the exact
commands; the [README](README.md) says what numericaltopo2d does.

## Setup

| Path | What |
|---|---|
| `src/topo2d.rs` | the optimiser: problem setup, filter, projection, OC/MMA updates, stress measure |
| `src/mg2d.rs`, `src/vcycle.rs` | geometric multigrid preconditioner for the 2D stiffness |
| `src/linalg.rs` | dot product and the preconditioned CG loop |
| `src/overhang.rs` | overhang (build direction) layer filter |
| `src/mma.rs` | method of moving asymptotes |
| `examples/refcases.rs` | fixed reference cases, checked against `examples/topo2d-reference.json` |

Needs a Rust toolchain (1.88 or newer); add the `wasm32-unknown-unknown` target for the WebAssembly check.

## Before you open a pull request

These are what CI runs (`.github/workflows/`):

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo run --release --example refcases -- --check examples/topo2d-reference.json
rustup target add wasm32-unknown-unknown && cargo build --release --target wasm32-unknown-unknown
```

## Conventions

- **GitHub Actions are pinned to a full commit SHA** with the version in a
  comment; Dependabot proposes updates.

## Issues and pull requests

Open an issue first for anything beyond a typo, saying what you want and why.
Work on a branch named `<issue number>-short-name`, and start the pull request
description with `Closes #<number>`. Wait for CI to be green; the maintainer
merges with a rebase (linear history).
