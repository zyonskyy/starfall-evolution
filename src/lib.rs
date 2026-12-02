//! Android shared-library façade.
//!
//! Reuses the exact same source as the desktop binary: `main.rs` is included
//! at the crate root, so `android_glue::quad_main` can call the macroquad
//! `main` that the attribute macro generated.

include!("main.rs");
