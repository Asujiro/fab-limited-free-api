use std::sync::Arc;
use db::repositories::AssetRepository;


#[derive(Clone)]
pub struct AppState {
    pub asset_repository: Arc<dyn AssetRepository>,
}