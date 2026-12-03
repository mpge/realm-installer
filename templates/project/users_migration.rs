use laravel::db::AnyTransaction;

/// Creates the accounts used for game login.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("users", |table| {
            table.id();
            table.string("email").unique();
            table.string("password");
            table.remember_token();
            table.timestamps();
        })
        .await
}
