use models::{Asset, RepositoryError};
use sqlx::sqlite::{SqlitePool, SqliteConnectOptions, SqliteJournalMode};
use std::str::FromStr;
use async_trait::async_trait;
use crate::repositories::AssetRepository;


fn map_err(err: sqlx::Error) -> RepositoryError {
    match err {
        sqlx::Error::RowNotFound => RepositoryError::NotFound,
        _ => RepositoryError::Database(err.to_string()),
    }
}

#[derive(sqlx::FromRow)]
struct AssetRow {
    pub id: String,
    pub name: String,
    pub url: String,
    pub description: Option<String>,
}

impl From<AssetRow> for Asset {
    fn from(row: AssetRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
            url: row.url,
            description: row.description,
        }
    }
}

pub struct SqliteAssetRepository {
    pool: sqlx::SqlitePool,
}

impl SqliteAssetRepository {
    pub async fn connect(database_url: &str) -> Result<Self, RepositoryError> {
        let options = SqliteConnectOptions::from_str(database_url).map_err(map_err)?.create_if_missing(true).journal_mode(SqliteJournalMode::Wal);
        

        let pool = SqlitePool::connect_with(options).await.map_err(map_err)?;

        sqlx::migrate!("./migrations").run(&pool).await.map_err(|e| RepositoryError::Database(e.to_string()))?;
        
        Ok(Self { pool })
    }

}

#[async_trait]
impl AssetRepository for SqliteAssetRepository {
    
   async fn delete_all(self: &Self) -> Result<(), RepositoryError>{
        let query = "DELETE FROM assets";
        sqlx::query(query).execute(&self.pool).await.map_err(map_err)?;
        Ok(())
    }

    async fn get_by_id(self: &Self, id: &str) -> Result<Asset, RepositoryError> {
        let query = "SELECT * FROM assets WHERE id = ?";
        let row: AssetRow = sqlx::query_as(query).bind(id).fetch_one(&self.pool).await.map_err(map_err)?;
        Ok(row.into())
    }

    async fn upsert(self: &Self, asset: &Asset) -> Result<(), RepositoryError> {
        let query = "INSERT INTO assets (id, name, url, description) VALUES (?, ?, ?, ?) ON CONFLICT(id) DO UPDATE SET name = excluded.name, url = excluded.url, description = excluded.description";
        sqlx::query(query)
            .bind(&asset.id)
            .bind(&asset.name)
            .bind(&asset.url)
            .bind(&asset.description)
            .execute(&self.pool)
            .await
            .map_err(map_err)?;
        Ok(())
    }

    async fn get_all(self: &Self) -> Result<Vec<Asset>, RepositoryError> {
        let rows: Vec<AssetRow> = sqlx::query_as("SELECT * FROM assets")
            .fetch_all(&self.pool)
            .await
            .map_err(map_err)?;
        Ok(rows.into_iter().map(|row| row.into()).collect())
    }

    async fn sync_assets(&self, assets: &[Asset]) -> Result<(), RepositoryError> {
        let mut tx = self.pool.begin().await.map_err(map_err)?;

        let upsert_query = "INSERT INTO assets (id, name, url, description)
                            VALUES (?, ?, ?, ?)
                            ON CONFLICT(id) DO UPDATE SET
                                name = excluded.name,
                                url = excluded.url,
                                description = excluded.description";

        for asset in assets {
            sqlx::query(upsert_query)
                .bind(&asset.id)
                .bind(&asset.name)
                .bind(&asset.url)
                .bind(&asset.description)
                .execute(&mut *tx)
                .await
                .map_err(map_err)?;
        }

        if assets.is_empty() {
            sqlx::query("DELETE FROM assets")
                .execute(&mut *tx)
                .await
                .map_err(map_err)?;
        } else {
            let mut qb = sqlx::QueryBuilder::new("DELETE FROM assets WHERE id NOT IN (");
            let mut separated = qb.separated(", ");
            for asset in assets {
                separated.push_bind(&asset.id);
            }
            separated.push_unseparated(")");

            qb.build()
                .execute(&mut *tx)
                .await
                .map_err(map_err)?;
        }

        tx.commit().await.map_err(map_err)?;
        Ok(())
    }
}

