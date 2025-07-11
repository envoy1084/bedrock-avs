pub mod echo;
pub mod validate;
pub mod health;

use axum::Router;

pub fn register_routes() -> Router {
    Router::new()
        .merge(health::routes())
        .merge(echo::routes())
        .merge(validate::routes())
}
