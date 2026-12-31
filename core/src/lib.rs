//! Everything that does not depend on Windows: character files, skeleton, poses and drawing (which uses SSE2, so it needs a 64-bit x86 processor).
mod four;
pub mod math;
pub mod motion;
pub mod pack;
pub mod random;
pub mod raster;
pub mod rig;
pub mod shelf;
pub mod brain;
