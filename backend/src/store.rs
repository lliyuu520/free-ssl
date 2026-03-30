use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{anyhow, Context};
use rusqlite::{params, types::Type, Connection, OptionalExtension, Row};

use crate::models::{
    expiry_after_days, is_expiring_soon, now_iso, CertificatePayload, CertificateRecord,
    DashboardResponse, Summary, TaskRecord,
};

#[derive(Clone)]
pub struct AppState {
    db_path: Arc<PathBuf>,
}

impl AppState {
    pub fn load(path: &Path) -> anyhow::Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("create dir {}", parent.display()))?;
        }

        let state = Self {
            db_path: Arc::new(path.to_path_buf()),
        };
        state.initialize()?;
        Ok(state)
    }

    pub fn dashboard(&self) -> anyhow::Result<DashboardResponse> {
        let certificates = self.list_certificates()?;
        let recent_tasks = self.list_tasks_with_limit(12)?;
        let running_tasks = self.count_running_tasks()?;

        let summary = Summary {
            total_certificates: certificates.len(),
            healthy_certificates: certificates
                .iter()
                .filter(|item| item.last_status == "healthy")
                .count(),
            expiring_soon: certificates
                .iter()
                .filter(|item| is_expiring_soon(&item.expires_at))
                .count(),
            running_tasks,
        };

        Ok(DashboardResponse {
            summary,
            certificates,
            recent_tasks,
        })
    }

    pub fn list_certificates(&self) -> anyhow::Result<Vec<CertificateRecord>> {
        let conn = self.connect()?;
        let mut statement = conn.prepare(
            "
            SELECT
                id,
                primary_domain,
                domains_json,
                contact_email,
                challenge_type,
                provider_type,
                acme_server,
                key_algorithm,
                dns_provider,
                webroot_path,
                reload_command,
                install_dir,
                issue_command,
                renew_command,
                cert_path,
                key_path,
                fullchain_path,
                auto_renew,
                last_status,
                last_error,
                last_issued_at,
                expires_at,
                created_at,
                updated_at
            FROM certificates
            ORDER BY updated_at DESC, id DESC
            ",
        )?;
        let rows = statement.query_map([], map_certificate_row)?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
            .map_err(anyhow::Error::from)
    }

    pub fn list_tasks(&self) -> anyhow::Result<Vec<TaskRecord>> {
        self.list_tasks_with_limit(50)
    }

    pub fn get_certificate(&self, id: u64) -> anyhow::Result<Option<CertificateRecord>> {
        let conn = self.connect()?;
        let record = conn
            .query_row(
                "
                SELECT
                    id,
                    primary_domain,
                    domains_json,
                    contact_email,
                    challenge_type,
                    provider_type,
                    acme_server,
                    key_algorithm,
                    dns_provider,
                    webroot_path,
                    reload_command,
                    install_dir,
                    issue_command,
                    renew_command,
                    cert_path,
                    key_path,
                    fullchain_path,
                    auto_renew,
                    last_status,
                    last_error,
                    last_issued_at,
                    expires_at,
                    created_at,
                    updated_at
                FROM certificates
                WHERE id = ?1
                ",
                [id as i64],
                map_certificate_row,
            )
            .optional()?;
        Ok(record)
    }

    pub fn save_certificate(
        &self,
        id: Option<u64>,
        payload: CertificatePayload,
    ) -> anyhow::Result<CertificateRecord> {
        validate_certificate_payload(&payload)?;

        let normalized_domains = normalize_domains(&payload.primary_domain, &payload.domains);
        let domains_json = serde_json::to_string(&normalized_domains).context("serialize domains")?;
        let now = now_iso();
        let mut conn = self.connect()?;
        let transaction = conn.transaction()?;

        let record_id = if let Some(id) = id {
            let updated = transaction.execute(
                "
                UPDATE certificates
                SET primary_domain = ?1,
                    domains_json = ?2,
                    contact_email = ?3,
                    challenge_type = ?4,
                    provider_type = ?5,
                    acme_server = ?6,
                    key_algorithm = ?7,
                    dns_provider = ?8,
                    webroot_path = ?9,
                    reload_command = ?10,
                    install_dir = ?11,
                    issue_command = ?12,
                    renew_command = ?13,
                    cert_path = ?14,
                    key_path = ?15,
                    fullchain_path = ?16,
                    auto_renew = ?17,
                    updated_at = ?18
                WHERE id = ?19
                ",
                params![
                    payload.primary_domain,
                    domains_json,
                    payload.contact_email,
                    payload.challenge_type,
                    payload.provider_type,
                    payload.acme_server,
                    payload.key_algorithm,
                    payload.dns_provider,
                    payload.webroot_path,
                    payload.reload_command,
                    payload.install_dir,
                    payload.issue_command,
                    payload.renew_command,
                    payload.cert_path,
                    payload.key_path,
                    payload.fullchain_path,
                    bool_to_int(payload.auto_renew),
                    now,
                    id as i64
                ],
            )?;
            if updated == 0 {
                return Err(anyhow!("certificate {} not found", id));
            }
            id
        } else {
            transaction.execute(
                "
                INSERT INTO certificates (
                    primary_domain,
                    domains_json,
                    contact_email,
                    challenge_type,
                    provider_type,
                    acme_server,
                    key_algorithm,
                    dns_provider,
                    webroot_path,
                    reload_command,
                    install_dir,
                    issue_command,
                    renew_command,
                    cert_path,
                    key_path,
                    fullchain_path,
                    auto_renew,
                    last_status,
                    last_error,
                    last_issued_at,
                    expires_at,
                    created_at,
                    updated_at
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, 'idle', '', NULL, NULL, ?18, ?19)
                ",
                params![
                    payload.primary_domain,
                    domains_json,
                    payload.contact_email,
                    payload.challenge_type,
                    payload.provider_type,
                    payload.acme_server,
                    payload.key_algorithm,
                    payload.dns_provider,
                    payload.webroot_path,
                    payload.reload_command,
                    payload.install_dir,
                    payload.issue_command,
                    payload.renew_command,
                    payload.cert_path,
                    payload.key_path,
                    payload.fullchain_path,
                    bool_to_int(payload.auto_renew),
                    now.clone(),
                    now
                ],
            )?;
            transaction.last_insert_rowid() as u64
        };

        transaction.commit()?;
        self.get_certificate(record_id)?
            .ok_or_else(|| anyhow!("certificate {} not found after save", record_id))
    }

    pub fn create_task(&self, certificate_id: u64, action: &str) -> anyhow::Result<TaskRecord> {
        let started_at = now_iso();
        let mut conn = self.connect()?;
        let transaction = conn.transaction()?;

        let inserted = transaction.execute(
            "
            INSERT INTO tasks (
                certificate_id,
                action,
                status,
                started_at,
                finished_at,
                log_output,
                error_message
            ) VALUES (?1, ?2, 'running', ?3, NULL, '', '')
            ",
            params![certificate_id as i64, action, started_at.clone()],
        );

        let task_id = match inserted {
            Ok(_) => transaction.last_insert_rowid() as u64,
            Err(error) => {
                let message = error.to_string();
                if message.contains("idx_tasks_running_unique") || message.contains("UNIQUE constraint failed") {
                    return Err(anyhow!("当前证书已有任务正在执行"));
                }
                return Err(error).context("insert task");
            }
        };

        transaction.commit()?;

        Ok(TaskRecord {
            id: task_id,
            certificate_id,
            action: action.to_owned(),
            status: "running".to_owned(),
            started_at,
            finished_at: None,
            log_output: String::new(),
            error_message: String::new(),
        })
    }

    pub fn finish_task_success(
        &self,
        certificate_id: u64,
        task_id: u64,
        log_output: String,
    ) -> anyhow::Result<()> {
        let mut conn = self.connect()?;
        let transaction = conn.transaction()?;
        let finished_at = now_iso();
        let expires_at = expiry_after_days(90);

        let updated_task = transaction.execute(
            "
            UPDATE tasks
            SET status = 'success',
                finished_at = ?1,
                log_output = ?2,
                error_message = ''
            WHERE id = ?3
            ",
            params![finished_at.clone(), log_output, task_id as i64],
        )?;
        if updated_task == 0 {
            return Err(anyhow!("task {} not found", task_id));
        }

        let updated_certificate = transaction.execute(
            "
            UPDATE certificates
            SET last_status = 'healthy',
                last_error = '',
                last_issued_at = ?1,
                expires_at = ?2,
                updated_at = ?3
            WHERE id = ?4
            ",
            params![
                finished_at.clone(),
                expires_at,
                finished_at,
                certificate_id as i64
            ],
        )?;
        if updated_certificate == 0 {
            return Err(anyhow!("certificate {} not found", certificate_id));
        }

        transaction.commit()?;
        Ok(())
    }

    pub fn finish_task_failure(
        &self,
        certificate_id: u64,
        task_id: u64,
        error_message: String,
    ) -> anyhow::Result<()> {
        let mut conn = self.connect()?;
        let transaction = conn.transaction()?;
        let finished_at = now_iso();

        let updated_task = transaction.execute(
            "
            UPDATE tasks
            SET status = 'failed',
                finished_at = ?1,
                error_message = ?2
            WHERE id = ?3
            ",
            params![finished_at.clone(), error_message.clone(), task_id as i64],
        )?;
        if updated_task == 0 {
            return Err(anyhow!("task {} not found", task_id));
        }

        let updated_certificate = transaction.execute(
            "
            UPDATE certificates
            SET last_status = 'error',
                last_error = ?1,
                updated_at = ?2
            WHERE id = ?3
            ",
            params![error_message, finished_at, certificate_id as i64],
        )?;
        if updated_certificate == 0 {
            return Err(anyhow!("certificate {} not found", certificate_id));
        }

        transaction.commit()?;
        Ok(())
    }

    fn initialize(&self) -> anyhow::Result<()> {
        let conn = self.connect()?;
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS certificates (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                primary_domain TEXT NOT NULL,
                domains_json TEXT NOT NULL,
                contact_email TEXT NOT NULL,
                challenge_type TEXT NOT NULL,
                provider_type TEXT NOT NULL,
                acme_server TEXT NOT NULL DEFAULT '',
                key_algorithm TEXT NOT NULL DEFAULT 'rsa',
                dns_provider TEXT NOT NULL,
                webroot_path TEXT NOT NULL DEFAULT '',
                reload_command TEXT NOT NULL DEFAULT '',
                install_dir TEXT NOT NULL,
                issue_command TEXT NOT NULL,
                renew_command TEXT NOT NULL,
                cert_path TEXT NOT NULL,
                key_path TEXT NOT NULL,
                fullchain_path TEXT NOT NULL,
                auto_renew INTEGER NOT NULL,
                last_status TEXT NOT NULL,
                last_error TEXT NOT NULL,
                last_issued_at TEXT NULL,
                expires_at TEXT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS tasks (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                certificate_id INTEGER NOT NULL,
                action TEXT NOT NULL,
                status TEXT NOT NULL,
                started_at TEXT NOT NULL,
                finished_at TEXT NULL,
                log_output TEXT NOT NULL,
                error_message TEXT NOT NULL,
                FOREIGN KEY(certificate_id) REFERENCES certificates(id) ON DELETE CASCADE
            );

            CREATE UNIQUE INDEX IF NOT EXISTS idx_tasks_running_unique
            ON tasks(certificate_id)
            WHERE status = 'running';
            ",
        )?;
        self.ensure_certificate_column("acme_server", "TEXT NOT NULL DEFAULT ''")?;
        self.ensure_certificate_column("key_algorithm", "TEXT NOT NULL DEFAULT 'rsa'")?;
        self.ensure_certificate_column("webroot_path", "TEXT NOT NULL DEFAULT ''")?;
        self.ensure_certificate_column("reload_command", "TEXT NOT NULL DEFAULT ''")?;
        Ok(())
    }

    fn connect(&self) -> anyhow::Result<Connection> {
        let conn = Connection::open(self.db_path.as_ref())
            .with_context(|| format!("open sqlite db {}", self.db_path.display()))?;
        conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            PRAGMA foreign_keys = ON;
            ",
        )?;
        Ok(conn)
    }

    fn list_tasks_with_limit(&self, limit: usize) -> anyhow::Result<Vec<TaskRecord>> {
        let conn = self.connect()?;
        let mut statement = conn.prepare(
            "
            SELECT
                id,
                certificate_id,
                action,
                status,
                started_at,
                finished_at,
                log_output,
                error_message
            FROM tasks
            ORDER BY id DESC
            LIMIT ?1
            ",
        )?;
        let rows = statement.query_map([limit as i64], map_task_row)?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
            .map_err(anyhow::Error::from)
    }

    fn count_running_tasks(&self) -> anyhow::Result<usize> {
        let conn = self.connect()?;
        let count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM tasks WHERE status = 'running'",
            [],
            |row| row.get(0),
        )?;
        Ok(count as usize)
    }

    fn ensure_certificate_column(&self, column_name: &str, definition: &str) -> anyhow::Result<()> {
        let conn = self.connect()?;
        let mut statement = conn.prepare("PRAGMA table_info(certificates)")?;
        let columns = statement.query_map([], |row| row.get::<_, String>(1))?;
        let existing_columns = columns.collect::<rusqlite::Result<Vec<_>>>()?;
        if existing_columns.iter().any(|item| item == column_name) {
            return Ok(());
        }

        let sql = format!("ALTER TABLE certificates ADD COLUMN {column_name} {definition}");
        conn.execute(&sql, [])?;
        Ok(())
    }
}

fn validate_certificate_payload(payload: &CertificatePayload) -> anyhow::Result<()> {
    if payload.primary_domain.trim().is_empty() {
        return Err(anyhow!("primary_domain 不能为空"));
    }
    if payload.contact_email.trim().is_empty() {
        return Err(anyhow!("contact_email 不能为空"));
    }
    if payload.install_dir.trim().is_empty() {
        return Err(anyhow!("install_dir 不能为空"));
    }
    if payload.provider_type.trim().is_empty() {
        return Err(anyhow!("provider_type 不能为空"));
    }
    if payload.provider_type == "acme_sh" {
        if payload.key_algorithm.trim().is_empty() {
            return Err(anyhow!("provider_type=acme_sh 时必须填写 key_algorithm"));
        }
        if payload.cert_path.trim().is_empty()
            || payload.key_path.trim().is_empty()
            || payload.fullchain_path.trim().is_empty()
        {
            return Err(anyhow!("provider_type=acme_sh 时必须填写证书输出路径"));
        }
        if payload.challenge_type == "http" && payload.webroot_path.trim().is_empty() {
            return Err(anyhow!("challenge_type=http 时必须填写 webroot_path"));
        }
        if payload.challenge_type == "dns" && payload.dns_provider.trim().is_empty() {
            return Err(anyhow!("challenge_type=dns 时必须填写 dns_provider"));
        }
    }
    Ok(())
}

fn normalize_domains(primary_domain: &str, domains: &[String]) -> Vec<String> {
    let mut normalized: Vec<String> = domains
        .iter()
        .map(|value| value.trim())
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
        .collect();
    if !normalized.iter().any(|item| item == primary_domain) {
        normalized.insert(0, primary_domain.to_owned());
    }
    normalized
}

fn map_certificate_row(row: &Row<'_>) -> rusqlite::Result<CertificateRecord> {
    let domains_json: String = row.get("domains_json")?;
    let domains = deserialize_domains(&domains_json)?;

    Ok(CertificateRecord {
        id: row.get::<_, i64>("id")? as u64,
        primary_domain: row.get("primary_domain")?,
        domains,
        contact_email: row.get("contact_email")?,
        challenge_type: row.get("challenge_type")?,
        provider_type: row.get("provider_type")?,
        acme_server: row.get("acme_server")?,
        key_algorithm: row.get("key_algorithm")?,
        dns_provider: row.get("dns_provider")?,
        webroot_path: row.get("webroot_path")?,
        reload_command: row.get("reload_command")?,
        install_dir: row.get("install_dir")?,
        issue_command: row.get("issue_command")?,
        renew_command: row.get("renew_command")?,
        cert_path: row.get("cert_path")?,
        key_path: row.get("key_path")?,
        fullchain_path: row.get("fullchain_path")?,
        auto_renew: row.get::<_, i64>("auto_renew")? != 0,
        last_status: row.get("last_status")?,
        last_error: row.get("last_error")?,
        last_issued_at: row.get("last_issued_at")?,
        expires_at: row.get("expires_at")?,
        created_at: row.get("created_at")?,
        updated_at: row.get("updated_at")?,
    })
}

fn map_task_row(row: &Row<'_>) -> rusqlite::Result<TaskRecord> {
    Ok(TaskRecord {
        id: row.get::<_, i64>("id")? as u64,
        certificate_id: row.get::<_, i64>("certificate_id")? as u64,
        action: row.get("action")?,
        status: row.get("status")?,
        started_at: row.get("started_at")?,
        finished_at: row.get("finished_at")?,
        log_output: row.get("log_output")?,
        error_message: row.get("error_message")?,
    })
}

fn deserialize_domains(value: &str) -> rusqlite::Result<Vec<String>> {
    serde_json::from_str(value).map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(0, Type::Text, Box::new(error))
    })
}

fn bool_to_int(value: bool) -> i64 {
    if value { 1 } else { 0 }
}
