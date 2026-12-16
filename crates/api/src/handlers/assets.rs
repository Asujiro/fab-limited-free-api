use axum::{Json, extract::{Path, State}, http::StatusCode};
use models::{Asset, RepositoryError};
use crate::state::AppState;

pub fn map_err(err: RepositoryError) -> StatusCode {
    match err {
        RepositoryError::NotFound => StatusCode::NOT_FOUND,
        RepositoryError::Database(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

#[utoipa::path(
    get,
    path = "/fab/assets",
    responses(
        (status = 200, description = "List of available Fab limited-free assets", body = [Asset]),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn get_assets(State(state): State<AppState>) -> Result<Json<Vec<Asset>>, StatusCode> {
    let assets = state.asset_repository.get_all().await.map_err(map_err)?;
    Ok(Json(assets))
}

#[utoipa::path(
    get,
    path = "/fab/assets/{id}",
    params(
        ("id" = String, Path, description = "Asset ID")
    ),
    responses(
        (status = 200, description = "Asset found", body = Asset),
        (status = 404, description = "Asset not found"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn get_asset_by_id(State(state): State<AppState>, Path(id): Path<String>) -> Result<Json<Asset>, StatusCode> {
    let asset = state.asset_repository.get_by_id(&id).await.map_err(map_err)?;
    Ok(Json(asset))
}