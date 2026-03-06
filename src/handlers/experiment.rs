use axum::{extract::{State, Path}, Json};
use crate::models::experiment::{ExperimentLog, CreateExperimentRequest};
use crate::db::pool::AppState;
use serde_json::{json, Value};
use uuid::Uuid;

pub async fn list_experiments(
    State(state): State<std::sync::Arc<AppState>>,
    Path(node_id): Path<Uuid>,
) -> Json<Vec<ExperimentLog>> {
    let sql = "SELECT * FROM experiment_logs WHERE node_id = $1 ORDER BY created_at DESC";
    let logs = sqlx::query_as::<_, ExperimentLog>(sql)
        .bind(node_id)
        .fetch_all(&state.db)
        .await
        .unwrap_or_default();
    Json(logs)
}

pub async fn add_experiment(
    State(state): State<std::sync::Arc<AppState>>,
    Path(node_id): Path<Uuid>,
    Json(payload): Json<CreateExperimentRequest>,
) -> Json<Value> {
    let sql = r#"
        INSERT INTO experiment_logs (node_id, hypothesis, action_taken)
        VALUES ($1, $2, $3)
    "#;
    let result = sqlx::query(sql)
        .bind(node_id)
        .bind(&payload.hypothesis)
        .bind(&payload.action_taken)
        .execute(&state.db)
        .await;

    match result {
        Ok(_) => Json(json!({"status": "success"})),
        Err(e) => Json(json!({"status": "error", "message": e.to_string()})),
    }
}