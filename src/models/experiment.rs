use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct ExperimentLog {
    pub id: Uuid,
    pub node_id: Uuid,
    pub hypothesis: String,
    pub action_taken: String,
    pub observation: Option<String>,
    pub conclusion: Option<String>,
    pub is_success: Option<bool>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateExperimentRequest {
    pub hypothesis: String,
    pub action_taken: String,
}