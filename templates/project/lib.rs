//! Game definitions and the Laravel Rust application.

#[cfg(feature = "server")]
mod app;
#[cfg(feature = "server")]
mod console;
pub mod game;
#[cfg(feature = "server")]
pub mod models;
#[cfg(any(feature = "server", feature = "testing"))]
pub mod routes;
#[cfg(feature = "server")]
pub mod testing;

#[cfg(feature = "server")]
pub use app::configure;
