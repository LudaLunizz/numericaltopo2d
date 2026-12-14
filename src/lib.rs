//! numericaltopo2d: a 2D SIMP topology optimiser (see README.md). The optimiser is [`topo2d`]; the other
//! modules are its solver parts: the multigrid preconditioner (`mg2d`, `vcycle`), the CG loop (`linalg`),
//! the overhang filter (`overhang`) and the method of moving asymptotes (`mma`).
pub mod linalg;
pub mod mg2d;
pub mod mma;
pub mod overhang;
pub mod topo2d;
pub mod vcycle;
