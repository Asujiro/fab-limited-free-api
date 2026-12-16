use db::repositories::AssetRepository;
use db::sqlite::SqliteAssetRepository;
use models::Asset;
use playwright_rs::api::LaunchOptions;
use playwright_rs::Playwright;

fn extract_id(href: &str) -> String {
    let without_query = href.split('?').next().unwrap_or(href);
    without_query
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or(without_query)
        .to_string()
}

fn build_full_url(page_url: &str, href: &str) -> String {
    if href.starts_with("http://") || href.starts_with("https://") {
        return href.to_string();
    }

    let base = page_url
        .split_once("://")
        .and_then(|(scheme, rest)| {
            rest.split('/')
                .next()
                .map(|host| format!("{scheme}://{host}"))
        })
        .unwrap_or_else(|| "https://www.fab.com".to_string());

    format!("{base}{href}")
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let playwright = Playwright::launch().await?;
    let options = LaunchOptions::default()
        .headless(true)
        .args(vec![
            "--disable-restore-session-state".to_string(),
            "--disable-blink-features=AutomationControlled".to_string(),
            "--disable-dev-shm-usage".to_string(),
            "--disable-gpu".to_string(),
        ]);

    let browser = playwright.chromium().launch_with_options(options).await?;
    let page = browser.new_page().await?;

    let fab_url = "https://www.fab.com/limited-time-free";
    page.goto(fab_url, None).await?;

    let links = page.locator("a[href^='/listings/']:has(.fabkit-Typography-ellipsisWrapper)");
    if let Err(e) = links.first().wait_for(None).await {
        eprintln!("Timed out waiting for listings: {e}");
    }

    let count = links.count().await?;
    println!("Found {count} limited-time free assets");

    let current_page_url = page.url();
    let mut discovered: Vec<(String, String)> = Vec::with_capacity(count);

    for i in 0..count {
        let link = links.nth(i as i32);

        let title = link.inner_text().await?;
        if let Some(href) = link.get_attribute("href").await? {
            let full_url = build_full_url(&current_page_url, &href);
            if !discovered.iter().any(|(_, u)| u == &full_url) {
                discovered.push((title.trim().to_string(), full_url));
            }
        }
    }

    let mut assets: Vec<Asset> = Vec::with_capacity(discovered.len());

    for (title, asset_url) in discovered {
        println!("Fetching details for '{title}'");

        if let Err(e) = page.goto(&asset_url, None).await {
            eprintln!("Failed to open '{asset_url}': {e}");
            continue;
        }

        let description = match page
            .locator("meta[name='description']")
            .first()
            .get_attribute("content")
            .await
        {
            Ok(Some(text)) if !text.trim().is_empty() => Some(text.trim().to_string()),
            _ => page
                .locator("meta[property='og:description']")
                .first()
                .get_attribute("content")
                .await
                .ok()
                .flatten()
                .map(|t| t.trim().to_string())
                .filter(|t| !t.is_empty()),
        };

        let id = extract_id(&asset_url);

        assets.push(Asset {
            id,
            name: title,
            url: asset_url,
            description,
        });
    }

    browser.close().await?;

    if assets.is_empty() {
        println!("No assets found, skipping database update.");
        return Ok(());
    }

    let database_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite:fab.db".to_string());
    let repo = SqliteAssetRepository::connect(&database_url)
        .await
        .map_err(|e| format!("Database connection failed: {e:?}"))?;

    repo.sync_assets(&assets)
        .await
        .map_err(|e| format!("Database sync failed: {e:?}"))?;

    println!("Synced {} assets to {database_url}", assets.len());

    Ok(())
}
