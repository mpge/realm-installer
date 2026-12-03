//! Local player account management.
use crate::models::User;
use laravel::{
    console::{Console, command},
    model::create,
};

/// Create a player account and prompt for its password.
#[command("player:create")]
async fn create_player(email: String, console: &mut Console) -> laravel::Result<()> {
    let password = console.password("Choose a password").required(true).await?;
    create!(User {
        email: &email,
        password: &password,
    })
    .await?;
    console.success("Player created.");
    Ok(())
}
