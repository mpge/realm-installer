//! Verifies the account migration, console command and game token route together.
#![cfg(feature = "server")]
use laravel::testing::prelude::*;
use std::collections::BTreeMap;

#[laravel::test]
async fn a_new_player_can_sign_in(app: Application) {
    app.command("migrate --force").await.assert_successful();
    app.command("player:create rowan@example.test")
        .expects_password("Choose a password", "test-password")
        .await
        .assert_successful();
    let response = app
        .post("/realm/token")
        .json(BTreeMap::from([
            ("email", "rowan@example.test"),
            ("password", "test-password"),
        ]))
        .await;
    response.assert_ok();
    assert!(
        response.json()["token"]
            .as_str()
            .is_some_and(|token| !token.is_empty())
    );
}
