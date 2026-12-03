//! Laravel application factory for HTTP and console tests.
use laravel::Application;

/// Creates an isolated SQLite application from the production configuration.
pub fn create() -> Application {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("DATABASE_URL", "sqlite::memory:"),
            ("DB_MAX_CONNECTIONS", "1"),
        ])
        .create()
}
