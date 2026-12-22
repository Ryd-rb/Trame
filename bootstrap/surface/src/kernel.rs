//! Both code generators share the existing checked native machine types.
//! The exact set of machine operations needed depends on the selected app.
#![forbid(unsafe_code)]
#[allow(dead_code)]
#[path = "../../native/src/lib.rs"]
mod native;
pub use native::*;
