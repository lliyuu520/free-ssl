use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CertificateRecord {
    pub id: u64,
    pub primary_domain: String,
    pub domains: Vec<String>,
    pub contact_email: String,
    pub challenge_type: String,
    pub provider_type: String,
    pub acme_server: String,
    pub key_algorithm: String,
    pub dns_provider: String,
    pub webroot_path: String,
    pub reload_command: String,
    pub install_dir: String,
    pub issue_command: String,
    pub renew_command: String,
    pub cert_path: String,
    pub key_path: String,
    pub fullchain_path: String,
    pub auto_renew: bool,
    pub last_status: String,
    pub last_error: String,
    pub last_issued_at: Option<String>,
    pub expires_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskRecord {
    pub id: u64,
    pub certificate_id: u64,
    pub action: String,
    pub status: String,
    pub started_at: String,
    pub finished_at: Option<String>,
    pub log_output: String,
    pub error_message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CertificatePayload {
    pub primary_domain: String,
    pub domains: Vec<String>,
    pub contact_email: String,
    pub challenge_type: String,
    pub provider_type: String,
    pub acme_server: String,
    pub key_algorithm: String,
    pub dns_provider: String,
    pub webroot_path: String,
    pub reload_command: String,
    pub install_dir: String,
    pub issue_command: String,
    pub renew_command: String,
    pub cert_path: String,
    pub key_path: String,
    pub fullchain_path: String,
    pub auto_renew: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct Summary {
    pub total_certificates: usize,
    pub healthy_certificates: usize,
    pub expiring_soon: usize,
    pub running_tasks: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct DashboardResponse {
    pub summary: Summary,
    pub certificates: Vec<CertificateRecord>,
    pub recent_tasks: Vec<TaskRecord>,
}

#[derive(Debug, Clone, Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
    pub timestamp: String,
}

pub fn now_iso() -> String {
    Utc::now().to_rfc3339()
}

pub fn expiry_after_days(days: i64) -> String {
    (Utc::now() + chrono::Duration::days(days)).to_rfc3339()
}

pub fn is_expiring_soon(value: &Option<String>) -> bool {
    let Some(timestamp) = value else {
        return false;
    };

    DateTime::parse_from_rfc3339(timestamp)
        .map(|expires_at| expires_at.with_timezone(&Utc) <= Utc::now() + chrono::Duration::days(15))
        .unwrap_or(false)
}
