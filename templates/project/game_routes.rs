//! Game action routes shared by the server and headless tests.
use crate::game::controllers::movement::Movement;
use realm::prelude::*;

/// Builds the authoritative game, including its built-in movement and chat routes.
pub fn server() -> GameServer {
    GameServer::new().router(|router| {
        router
            .action("player.stop", Movement::stop)
            .guard(MustBeAlive);
    })
}
