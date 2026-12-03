use anyhow::{Context, Result, ensure};
use serde_json::Value;
use std::{path::PathBuf, process::Stdio, time::Duration};
use tokio::process::{Child, Command};

// Ask Cargo for the executable so workspace, target and profile overrides all work.
fn server_binary() -> Result<PathBuf> {
    let output = crate::cargo()
        .args([
            "build",
            "--bin",
            "server",
            "--features",
            "server",
            "--message-format=json-render-diagnostics",
        ])
        .stderr(Stdio::inherit())
        .output()
        .context("build the server binary")?;
    ensure!(
        output.status.success(),
        "server build exited with {}",
        output.status
    );
    std::str::from_utf8(&output.stdout)?
        .lines()
        .filter_map(|line| {
            let msg: Value = serde_json::from_str(line).ok()?;
            if msg["reason"] == "compiler-artifact"
                && msg["target"]["name"] == "server"
                && msg["target"]["kind"].as_array()?.iter().any(|k| k == "bin")
            {
                msg["executable"].as_str().map(PathBuf::from)
            } else {
                None
            }
        })
        .next()
        .context("Cargo did not report the server executable")
}

async fn stop(child: &mut Child, interrupted: bool) -> std::io::Result<()> {
    if child.try_wait()?.is_some() {
        return Ok(());
    }
    #[cfg(unix)]
    {
        use rustix::process::{Pid, Signal, kill_process};
        if let Some(pid) = child.id().and_then(|id| Pid::from_raw(id as i32)) {
            // Also works when only the supervisor received the interrupt.
            let _ = kill_process(pid, Signal::TERM);
        }
    }
    // Windows delivers console Ctrl-C to both children. Let Laravel flush its
    // player store before escalating. A peer failure has no console signal.
    if (interrupted || cfg!(unix))
        && let Ok(status) = tokio::time::timeout(Duration::from_secs(20), child.wait()).await
    {
        status?;
        return Ok(());
    }
    child.kill().await
}

pub(crate) fn run() -> Result<()> {
    let binary = server_binary()?;
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?
        .block_on(async {
            #[cfg(unix)]
            let mut interrupt =
                tokio::signal::unix::signal(tokio::signal::unix::SignalKind::interrupt())?;
            #[cfg(windows)]
            let mut interrupt = tokio::signal::windows::ctrl_c()?;
            let launch = |name: &str| {
                Command::new(&binary)
                    .arg(name)
                    .kill_on_drop(true)
                    .spawn()
                    .with_context(|| format!("start {name}"))
            };
            let mut http = launch("serve")?;
            let mut game = match launch("game:serve") {
                Ok(game) => game,
                Err(error) => {
                    stop(&mut http, false).await?;
                    return Err(error);
                }
            };
            let first = tokio::select! {
                biased;
                _ = interrupt.recv() => None,
                status = http.wait() => Some(("serve", status)),
                status = game.wait() => Some(("game:serve", status)),
            };
            let interrupted = first.is_none();
            let (http_stop, game_stop) =
                tokio::join!(stop(&mut http, interrupted), stop(&mut game, interrupted));
            http_stop.context("stop HTTP server")?;
            game_stop.context("stop game server")?;
            if let Some((name, status)) = first {
                let status = status?;
                ensure!(status.success(), "{name} exited with {status}");
            }
            Ok(())
        })
}
