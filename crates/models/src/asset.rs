use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
pub struct Asset {
    pub id: String,
    pub name: String,
    pub url: String,
    pub description: Option<String>,
}