use axum::{routing::get, Router};
use crate::state::AppState;
use crate::handlers::assets::{get_assets, get_asset_by_id};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/fab/assets", get(get_assets))
        .route("/fab/assets/{id}", get(get_asset_by_id))
}