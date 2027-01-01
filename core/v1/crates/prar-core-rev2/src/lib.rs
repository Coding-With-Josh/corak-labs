//! prar-core: P-RAR v0.1 offline engine (draft spec rev 2).
//! Not validated. Not novel. Synthetic/offline use only.

pub mod assimilation;
pub mod recognition;
pub mod retention;
pub mod store;
pub mod time;
pub mod types;

pub use types::{PrarConfig, SpecVersion};
