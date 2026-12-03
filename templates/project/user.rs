//! Player accounts for the game token endpoint.
use laravel::{
    auth::{Authenticatable, RememberToken},
    hash::PasswordHash,
    model::model,
    time::Timestamp,
};

/// A player who can sign in with an email address and password.
#[model]
#[derive(Authenticatable)]
pub struct User {
    /// Numeric ID shared with the game server.
    pub id: i64,
    /// Login address.
    pub email: String,
    /// Stored password hash.
    #[serde(skip)]
    pub password: PasswordHash,
    /// Optional persistent session credential.
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    /// Time this account was created.
    pub created_at: Timestamp,
    /// Time of the most recent account change.
    pub updated_at: Timestamp,
}
