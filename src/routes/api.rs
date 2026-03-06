use axum::{routing::{get, post}, Router};
use crate::handlers::{node, experiment, error_log};
use crate::db::pool::AppState;
use std::sync::Arc;

pub fn create_router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/nodes", get(node::list_nodes).post(node::create_node))
        // 节点原则更新
        .route("/nodes/:id/principle", post(node::update_principle))
        // 实验记录
        .route(
            "/nodes/:id/experiments",
            get(experiment::list_experiments).post(experiment::add_experiment),
        )
        // 误差记录
        .route("/nodes/:id/errors", post(error_log::add_error))
        .with_state(state)
}