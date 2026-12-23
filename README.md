# numericaltopo2d

A 2D SIMP topology optimiser in Rust: it finds the stiffest (or the lightest) shape for a flat part
on a regular grid of square plane-stress cells. MIT licensed: free for anyone to use, also commercially.
No dependencies besides `serde_json`, no `unsafe`, and it builds for WebAssembly.

<img src="docs/demo.gif" width="860" alt="numericaltopo2d optimising a cantilever around a hole that must stay empty">

It is the optimiser of the [Generative Design Engine](https://github.com/LudaLunizz/Generative-design-plugin-for-SolidCraft)
plugin for SolidCraft, published on its own.

## What it does

- Bilinear Q4 plane-stress cells (closed-form 8x8 stiffness), SIMP penalisation.
- Density filter, optional Heaviside projection with beta continuation (black-and-white designs with a
  minimum member size).
- Stiffest part at a material share (optimality criteria), several load cases (sum of compliances, or the
  worst one with MMA), or the lightest part that keeps the von Mises stress under a limit (p-norm stress
  measure after Le et al. 2010, MMA), with optional deflection limits per load case.
- Conjugate gradients with a geometric multigrid preconditioner (or Jacobi), warm-started.
- Load cases: MBB half beam, cantilever, tip pad on a tapered beam, or any custom set of held nodes,
  rollers, loads, kept and empty cells.
- Symmetry planes, pattern repetition, and an overhang limit for 3D printing (Langelaar's layer filter).

## Use

```toml
[dependencies]
numericaltopo2d = { git = "https://github.com/LudaLunizz/numericaltopo2d" }
```

The `Problem` fields are documented in `src/topo2d.rs`; `examples/refcases.rs` builds a full `Problem` for
every load case and goal. The core call is:

```rust
let out = numericaltopo2d::topo2d::optimise(&problem, |_iteration, _it| true); // return false to cancel
println!("compliance {}", out.history.last().unwrap().compliance);
for line in numericaltopo2d::topo2d::ascii(&out.density, problem.nx, problem.ny, 80) {
    println!("{line}");
}
```

## Check it

```bash
cargo test
cargo run --release --example refcases -- --check examples/topo2d-reference.json
```

`refcases` runs 12 fixed optimiser cases plus the element stiffness and one plain analysis, and compares them
with `examples/topo2d-reference.json` (within 0.4 %). The MBB half beam, 60 x 20 cells, 50 % material, filter
radius 1.5, 200 iterations, gives a compliance of 218.558; the published 88-line code gives 218.587 (0.013 %).

## Clean room

`src/topo2d.rs` was written from scratch in a separate sandbox. The writer worked from the module's public
interface (signatures and doc comments), the published method papers (Bendsøe & Sigmund 2003; Sigmund 2001;
Andreassen et al. 2011 and Wang, Lazarov & Sigmund 2011 for the method only; Svanberg 1987/2002; Le et al.
2010), textbook finite elements and our own research notes. It never opened the earlier version, its history,
or the published 88/99-line codes or any port of them. The reference numbers came from running the earlier
version as a black box (outputs only). The solver parts next to it (`mg2d`, `vcycle`, `linalg`, `overhang`,
`mma`) are the plugin's own code, unchanged apart from leaving out its GPU path and two lint updates
(`as_chunks`, `is_multiple_of`) for Rust 1.88, the oldest version that builds it.

## Licence

Copyright © 2026 LudaLunizz.

MIT, see [LICENSE](LICENSE).

Contact: hello@ludalunizz.com.
