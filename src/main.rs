//! Project scaffolding and local development commands for Realm games.

mod generate;
mod project;
mod serve;

use anyhow::{Context, Result, ensure};
use clap::{Parser, Subcommand};
use generate::Kind;
use std::{env, ffi::OsString, process::Command};

#[derive(Parser)]
#[command(name = "realm", version, about)]
struct Cli {
    #[command(subcommand)]
    command: Task,
}

#[derive(Subcommand)]
enum Task {
    /// Create a game project in a new directory.
    New { name: String },
    /// Run HTTP and game servers together until Ctrl-C.
    Serve,
    /// Launch the native client using REALM_TOKEN and optionally REALM_URL.
    Play,
    /// Build both the server and client binaries.
    Build,
    /// Run the game's test suite.
    Test,
    /// Run the game's Cargo benchmarks.
    Benchmark,
    #[command(flatten)]
    Make(Kind),
}

fn cargo() -> Command {
    Command::new(env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo")))
}

fn run_cargo(args: &[&str]) -> Result<()> {
    let status = cargo().args(args).status().context("could not run Cargo")?;
    ensure!(status.success(), "cargo {} exited with {status}", args[0]);
    Ok(())
}

fn main() -> Result<()> {
    match Cli::parse().command {
        Task::New { name } => project::create(&name),
        Task::Serve => serve::run(),
        Task::Play => run_cargo(&[
            "run",
            "--no-default-features",
            "--features",
            "client",
            "--bin",
            "client",
        ]),
        Task::Build => run_cargo(&["build", "--features", "server,client", "--bins"]),
        Task::Test => run_cargo(&["test", "--features", "testing"]),
        Task::Benchmark => run_cargo(&["bench"]),
        Task::Make(generator) => generator.write(),
    }
}
