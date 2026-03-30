use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde_json::{json, Value};

use crate::{
    executor::execute_action,
    models::{CertificatePayload, CertificateRecord, DashboardResponse, TaskRecord},
    store::AppState,
};

pub async fn dashboard(
    State(state): State<AppState>,
) -> Result<Json<DashboardResponse>, (StatusCode, Json<Value>)> {
    state
        .dashboard()
        .map(Json)
        .map_err(internal_error)
}

pub async fn list_certificates(
    State(state): State<AppState>,
) -> Result<Json<Vec<CertificateRecord>>, (StatusCode, Json<Value>)> {
    state
        .list_certificates()
        .map(Json)
        .map_err(internal_error)
}

pub async fn get_certificate(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<Json<CertificateRecord>, (StatusCode, Json<Value>)> {
    match state.get_certificate(id).map_err(internal_error)? {
        Some(record) => Ok(Json(record)),
        None => Err(not_found("证书记录不存在")),
    }
}

pub async fn create_certificate(
    State(state): State<AppState>,
    Json(payload): Json<CertificatePayload>,
) -> Result<(StatusCode, Json<CertificateRecord>), (StatusCode, Json<Value>)> {
    state
        .save_certificate(None, payload)
        .map(|record| (StatusCode::CREATED, Json(record)))
        .map_err(bad_request_or_internal)
}

pub async fn update_certificate(
    State(state): State<AppState>,
    Path(id): Path<u64>,
    Json(payload): Json<CertificatePayload>,
) -> Result<Json<CertificateRecord>, (StatusCode, Json<Value>)> {
    state
        .save_certificate(Some(id), payload)
        .map(Json)
        .map_err(bad_request_or_internal)
}

pub async fn list_tasks(
    State(state): State<AppState>,
) -> Result<Json<Vec<TaskRecord>>, (StatusCode, Json<Value>)> {
    state.list_tasks().map(Json).map_err(internal_error)
}

pub async fn run_action(
    State(state): State<AppState>,
    Path((id, action)): Path<(u64, String)>,
) -> Result<(StatusCode, Json<Value>), (StatusCode, Json<Value>)> {
    if action != "issue" && action != "renew" {
        return Err(not_found("不支持的任务动作"));
    }

    let certificate = state
        .get_certificate(id)
        .map_err(internal_error)?
        .ok_or_else(|| not_found("证书记录不存在"))?;
    let task = state
        .create_task(id, &action)
        .map_err(bad_request_or_internal)?;

    tokio::spawn(run_certificate_task(state.clone(), certificate, task.id, action.clone()));

    Ok((
        StatusCode::ACCEPTED,
        Json(json!({
            "message": "任务已启动",
            "task_id": task.id,
            "action": action
        })),
    ))
}

async fn run_certificate_task(
    state: AppState,
    certificate: CertificateRecord,
    task_id: u64,
    action: String,
) {
    match execute_action(&certificate, &action).await {
        Ok(output) => {
            let _ = state.finish_task_success(certificate.id, task_id, output);
        }
        Err(error_message) => {
            let _ = state.finish_task_failure(certificate.id, task_id, error_message.to_string());
        }
    }
}

fn internal_error(error: anyhow::Error) -> (StatusCode, Json<Value>) {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(json!({
            "message": error.to_string()
        })),
    )
}

fn bad_request_or_internal(error: anyhow::Error) -> (StatusCode, Json<Value>) {
    let message = error.to_string();
    if message.contains("不能为空") || message.contains("not found") || message.contains("正在执行") {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({
                "message": message
            })),
        )
    } else {
        internal_error(error)
    }
}

fn not_found(message: &str) -> (StatusCode, Json<Value>) {
    (
        StatusCode::NOT_FOUND,
        Json(json!({
            "message": message
        })),
    )
}
