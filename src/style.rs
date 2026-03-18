// Compatibility shim: re-export style primitives from the south_north crate.
// Many modules in this crate reference `crate::style::*`; provide a thin
// compatibility layer by re-exporting the `south_north::style` module.

pub use crate::south_north::style::*;
