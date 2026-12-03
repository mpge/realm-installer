//! Exercises the same game routes as the running server.
#![cfg(feature = "testing")]
use realm::prelude::*;

#[test]
fn stopping_cancels_the_players_destination() {
    let mut game = TestGame::with_server(app::routes::game::server());
    let player = game.player().spawn();
    player.action("player.move", Position([8.0, 0.0])).unwrap();
    game.advance_ticks(1);
    let position = || game.with_game(|g| *g.world.get::<Position>(player.entity()).unwrap());
    let first_step = position();
    assert!(first_step.0[0] > 0.0);
    player.action("player.stop", ()).unwrap();
    game.advance_ticks(4);
    assert_eq!(position(), first_step);
}
