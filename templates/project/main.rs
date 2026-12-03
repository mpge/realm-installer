//! HTTP server and application console.
fn main() -> std::process::ExitCode {
    app::configure().run()
}
