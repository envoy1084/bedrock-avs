pub mod echo;
pub mod health;

use axum::Router;

pub fn register_routes() -> Router {
    Router::new().merge(health::routes()).merge(echo::routes())
}
