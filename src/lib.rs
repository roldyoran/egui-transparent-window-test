//! Librería: composición de módulos sin efectos laterales.
//!
//! `main.rs` solo arranca; la ventana vive en [`app`] y la matemática
//! testeable en [`geometry`].

pub mod app;
pub mod config;
pub mod geometry;

pub use app::{TransparentApp, create_app};
