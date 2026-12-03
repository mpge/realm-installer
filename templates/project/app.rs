use crate::{models::User, routes};
use laravel::{Application, foundation::ApplicationBuilder, model};
use realm::RealmServiceProvider;

/// Configures HTTP, authentication, game commands and migrations.
pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_providers(|providers| {
            providers.add(RealmServiceProvider::<User>::new(routes::game::server));
        })
        .with_routing(|routes, _| {
            routes.health("/up");
        })
}
