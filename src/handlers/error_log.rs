use axum::{extract::{State, Path}, Json};
use crate::models::error_log::CreateErrorRequest; 
use crate::db::pool::AppState;
use serde_json::{json, Value};
use uuid::Uuid;

pub async fn add_error(
    State(state): State<std::sync::Arc<AppState>>,
    Path(node_id): Path<Uuid>,
    Json(payload): Json<CreateErrorRequest>,
) -> Json<Value> {
    let sql = r#"
        INSERT INTO error_analysis (node_id, error_type, evidence, fix_plan)
        VALUES ($1, $2, $3, $4)
    "#;
    let result = sqlx::query(sql)
        .bind(node_id)
        .bind(&payload.error_type)
        .bind(&payload.evidence)
        .bind(&payload.fix_plan)
        .execute(&state.db)
        .await;

    match result {
        Ok(_) => Json(json!({"status": "success"})),
        Err(e) => Json(json!({"status": "error", "message": e.to_string()})),
    }
}