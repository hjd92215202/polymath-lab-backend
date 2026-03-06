use serde::{Deserialize, Serialize};
use sqlx::types::JsonValue;
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct ResearchNode {
    pub id: Uuid,
    pub domain_name: String,
    pub title: String,
    pub pain_point: Option<String>,
    pub first_principles: Option<String>,
    pub gold_insight: Option<String>,
    pub domain_data: JsonValue,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub exp_count: Option<i64>,
    pub err_count: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct CreateNodeRequest {
    pub domain_name: String,
    pub title: String,
    pub pain_point: Option<String>,
    pub first_principles: Option<String>,
    pub domain_data: Option<JsonValue>,
}