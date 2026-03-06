use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct ErrorAnalysis {
    pub id: Uuid,
    pub node_id: Uuid,
    pub error_type: String,
    pub evidence: String,
    pub fix_plan: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateErrorRequest {
    pub error_type: String,
    pub evidence: String,
    pub fix_plan: String,
}