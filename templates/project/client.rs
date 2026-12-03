//! Native client for the game.
use app::game::scenes::playfield::Playfield;
use realm::{client::ClientApp, render::WindowConfig};
use std::env;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let token = env::var("REALM_TOKEN").map_err(|_| "set REALM_TOKEN from POST /realm/token")?;
    realm::client::run(ClientApp {
        url: env::var("REALM_URL").unwrap_or_else(|_| "ws://127.0.0.1:7777".into()),
        token,
        window: WindowConfig {
            title: env!("CARGO_PKG_NAME").into(),
            ..Default::default()
        },
        view: Playfield::default(),
    })
}
