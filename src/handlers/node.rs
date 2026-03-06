use crate::db::pool::AppState;
use crate::models::node::{CreateNodeRequest, ResearchNode};
use axum::{
    extract::{Path, State},
    Json,
};
use serde_json::{json, Value};
use sqlx::Row;
use uuid::Uuid;

pub async fn list_nodes(State(state): State<std::sync::Arc<AppState>>) -> Json<Vec<ResearchNode>> {
    let sql = r#"
        SELECT n.*, 
               (SELECT COUNT(*) FROM experiment_logs WHERE node_id = n.id) as exp_count,
               (SELECT COUNT(*) FROM error_analysis WHERE node_id = n.id) as err_count
        FROM research_nodes n ORDER BY n.created_at DESC
    "#;
    let nodes = sqlx::query_as::<_, ResearchNode>(sql).fetch_all(&state.db).await;
    match nodes {
        Ok(list) => Json(list),
        Err(_) => Json(vec![]),
    }
}

pub async fn create_node(
    State(state): State<std::sync::Arc<AppState>>,
    Json(payload): Json<CreateNodeRequest>,
) -> Json<Value> {
    // 1. 打印收到的请求详情（用于排查前端传值问题）
    tracing::info!("收到创建请求: 标题='{}', 领域='{}'", payload.title, payload.domain_name);

    let sql = r#"
        INSERT INTO research_nodes (domain_name, title, pain_point, first_principles, domain_data)
        VALUES ($1, $2, $3, $4, $5) 
        RETURNING id
    "#;

    // 2. 执行数据库操作
    let result = sqlx::query(sql)
        .bind(&payload.domain_name)
        .bind(&payload.title)
        .bind(&payload.pain_point)
        .bind(&payload.first_principles)
        .bind(payload.domain_data.unwrap_or(json!({})))
        .fetch_one(&state.db) // 因为有 RETURNING id，所以用 fetch_one
        .await;

    match result {
        Ok(row) => {
            // 3. 提取生成的 ID (PgRow 不支持 Debug，但可以通过 .get 提取数据)
            let id: uuid::Uuid = row.get("id"); 
            tracing::info!("✅ 数据库插入成功，新节点 ID: {}", id);
            
            Json(json!({
                "status": "success",
                "id": id
            }))
        }
        Err(e) => {
            // 4. 打印具体的错误详情 (使用 {} 打印 Display 信息，比 {:?} 更易读)
            tracing::error!("❌ 数据库插入失败！原因: {}", e);
            
            Json(json!({
                "status": "error",
                "message": format!("数据库存储失败: {}", e)
            }))
        }
    }
}

pub async fn update_principle(
    State(state): State<std::sync::Arc<AppState>>,
    Path(id): Path<Uuid>, // 【修复点】这里必须写成 Path(id): Path<Uuid>
    Json(payload): Json<Value>,
) -> Json<Value> {
    let principle = payload.get("principle").and_then(|v| v.as_str()).unwrap_or("");
    
    let sql = "UPDATE research_nodes SET first_principles = $1, updated_at = NOW() WHERE id = $2";
    
    match sqlx::query(sql)
        .bind(principle)
        .bind(id)
        .execute(&state.db)
        .await 
    {
        Ok(_) => {
            tracing::info!("✅ 节点 {} 的本质逻辑已更新", id);
            Json(json!({"status": "success"}))
        },
        Err(e) => {
            tracing::error!("❌ 更新失败: {}", e);
            Json(json!({"status": "error", "message": e.to_string()}))
        }
    }
}