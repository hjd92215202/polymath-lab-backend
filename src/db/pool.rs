use sqlx::{Pool, Postgres};

pub struct AppState {
    pub db: Pool<Postgres>,
}

pub async fn create_pool(url: &str) -> Pool<Postgres> {
    sqlx::postgres::PgPoolOptions::new()
        .max_connections(5)
        .connect(url)
        .await
        .expect("无法连接到数据库")
}