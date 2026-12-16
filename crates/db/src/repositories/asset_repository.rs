use async_trait::async_trait;
use models::{Asset, RepositoryError};

#[async_trait]
pub trait AssetRepository: Send + Sync {
    
    async fn get_all(&self) -> Result<Vec<Asset>, RepositoryError>;

    async fn get_by_id(&self, id: &str) -> Result<Asset, RepositoryError>;

    async fn upsert(&self, asset: &Asset) -> Result<(), RepositoryError>;

    async fn delete_all(&self) -> Result<(), RepositoryError>;

    async fn sync_assets(&self, assets: &[Asset]) -> Result<(), RepositoryError>;

}