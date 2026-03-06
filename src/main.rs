mod models;
mod handlers;
mod routes;
mod db;

use std::sync::Arc;
use crate::db::pool::{create_pool, AppState};
use crate::routes::api::create_router;
use tower_http::cors::{Any, CorsLayer};

#[tokio::main]
async fn main() -> anyhow::Result<()> { // 使用 anyhow 处理错误
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt::init();

    let db_url = std::env::var("DATABASE_URL").expect("未设置 DATABASE_URL");
    let pool = create_pool(&db_url).await;
    let shared_state = Arc::new(AppState { db: pool });

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // 显式指定 Router 类型以辅助编译器
    let app: axum::Router = create_router(shared_state).layer(cors);

    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], 3000));
    tracing::info!("🚀 万物研究员系统后端已启动: http://{}", addr);
    
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}