mod handlers;
mod routes;
mod state;

use std::sync::Arc;
use db::sqlite::SqliteAssetRepository;
use models::Asset;
use state::AppState;
use utoipa::OpenApi;
use utoipa_swagger_ui::{Config, SwaggerUi, Url};

#[derive(OpenApi)]
#[openapi(
    paths(
        handlers::assets::get_assets,
        handlers::assets::get_asset_by_id,
    ),
    components(schemas(Asset)),
    info(
        title = "Fab Limited Free API",
        version = "0.1.0",
        description = "REST API for current Fab limited-time free assets"
    )
)]
struct ApiDoc;

#[tokio::main]
async fn main() {
    let database_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite:fab.db".to_string());
    let bind_addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:3001".to_string());

    let repo = SqliteAssetRepository::connect(&database_url)
        .await
        .expect("Failed to connect to database");
    let app_state = AppState {
        asset_repository: Arc::new(repo),
    };

    let mut swagger_urls = vec![Url::with_primary("Fab Assets", "/fab/openapi.json", true)];
    if let Ok(extra) = std::env::var("SWAGGER_EXTRA_URLS") {
        let extra: &'static str = Box::leak(extra.into_boxed_str());
        for entry in extra.split(',') {
            if let Some((name, url)) = entry.split_once('=') {
                let name = name.trim();
                let url = url.trim();
                if !name.is_empty() && !url.is_empty() {
                    swagger_urls.push(Url::new(name, url));
                }
            }
        }
    }

    let app = routes::assets::router()
        .with_state(app_state)
        .merge(
            SwaggerUi::new("/swagger-ui")
                .url("/fab/openapi.json", ApiDoc::openapi())
                .config(Config::new(swagger_urls)),
        );

    let listener = tokio::net::TcpListener::bind(&bind_addr)
        .await
        .expect("Failed to bind address");

    println!("Listening on http://{bind_addr}");
    println!("Swagger UI available at http://{bind_addr}/swagger-ui");
    axum::serve(listener, app).await.unwrap();
}
