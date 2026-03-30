use std::{path::Path, process::Stdio};

use anyhow::{anyhow, Result};
use tokio::{
    process::Command,
    time::{sleep, Duration},
};

use crate::models::CertificateRecord;

pub async fn execute_action(certificate: &CertificateRecord, action: &str) -> Result<String> {
    match certificate.provider_type.as_str() {
        "shell" => execute_shell(certificate, action).await,
        "acme_sh" => execute_acme_sh(certificate, action).await,
        _ => execute_mock(certificate, action).await,
    }
}

async fn execute_mock(certificate: &CertificateRecord, action: &str) -> Result<String> {
    sleep(Duration::from_secs(1)).await;
    Ok(format!(
        "模拟执行完成: provider_type={} action={} primary_domain={}",
        certificate.provider_type, action, certificate.primary_domain
    ))
}

async fn execute_shell(certificate: &CertificateRecord, action: &str) -> Result<String> {
    let template = if action == "renew" {
        certificate.renew_command.trim()
    } else {
        certificate.issue_command.trim()
    };

    if template.is_empty() {
        return Err(anyhow!(
            "provider_type=shell 时必须提供 {}",
            if action == "renew" {
                "renew_command"
            } else {
                "issue_command"
            }
        ));
    }

    let rendered = render_template(certificate, template);
    run_shell(rendered).await
}

async fn execute_acme_sh(certificate: &CertificateRecord, action: &str) -> Result<String> {
    validate_acme_sh(certificate)?;
    let command = if action == "renew" {
        build_acme_sh_renew_command(certificate)
    } else {
        build_acme_sh_issue_command(certificate)
    };

    run_shell(command).await
}

fn validate_acme_sh(certificate: &CertificateRecord) -> Result<()> {
    if certificate.challenge_type == "http" && certificate.webroot_path.trim().is_empty() {
        return Err(anyhow!("challenge_type=http 时必须提供 webroot_path"));
    }

    if certificate.challenge_type == "dns" && certificate.dns_provider.trim().is_empty() {
        return Err(anyhow!("challenge_type=dns 时必须提供 dns_provider"));
    }

    if certificate.key_algorithm.trim().is_empty() {
        return Err(anyhow!("provider_type=acme_sh 时必须提供 key_algorithm"));
    }

    if certificate.cert_path.trim().is_empty()
        || certificate.key_path.trim().is_empty()
        || certificate.fullchain_path.trim().is_empty()
    {
        return Err(anyhow!(
            "provider_type=acme_sh 时必须提供 cert_path、key_path、fullchain_path"
        ));
    }

    Ok(())
}

fn build_acme_sh_issue_command(certificate: &CertificateRecord) -> String {
    let acme_bin = resolve_acme_sh_bin();
    let issue_command = format!(
        "{acme_bin} --issue{server_args}{domain_args}{challenge_args}{key_type_args} --accountemail {email}",
        acme_bin = acme_bin,
        server_args = build_acme_server_args(certificate),
        domain_args = build_domain_args(certificate),
        challenge_args = build_challenge_args(certificate),
        key_type_args = build_key_type_args(certificate),
        email = shell_quote(&certificate.contact_email),
    );

    format!(
        "{issue_command} && {install_command}",
        issue_command = issue_command,
        install_command = build_acme_install_command(certificate),
    )
}

fn build_acme_sh_renew_command(certificate: &CertificateRecord) -> String {
    let acme_bin = resolve_acme_sh_bin();
    let renew_command = format!(
        "{acme_bin} --renew -d {primary_domain}{server_args}{key_type_args}",
        acme_bin = acme_bin,
        primary_domain = shell_quote(&certificate.primary_domain),
        server_args = build_acme_server_args(certificate),
        key_type_args = build_key_type_args(certificate),
    );

    format!(
        "{renew_command} && {install_command}",
        renew_command = renew_command,
        install_command = build_acme_install_command(certificate),
    )
}

fn build_acme_install_command(certificate: &CertificateRecord) -> String {
    let acme_bin = resolve_acme_sh_bin();
    format!(
        "{acme_bin} --install-cert -d {primary_domain}{key_type_args} --key-file {key_path} \
--cert-file {cert_path} --fullchain-file {fullchain_path}{reload_args}",
        acme_bin = acme_bin,
        primary_domain = shell_quote(&certificate.primary_domain),
        key_type_args = build_key_type_args(certificate),
        key_path = shell_quote(&certificate.key_path),
        cert_path = shell_quote(&certificate.cert_path),
        fullchain_path = shell_quote(&certificate.fullchain_path),
        reload_args = build_reload_args(certificate),
    )
}

fn build_domain_args(certificate: &CertificateRecord) -> String {
    certificate
        .domains
        .iter()
        .map(|domain| format!(" -d {}", shell_quote(domain)))
        .collect::<String>()
}

fn build_challenge_args(certificate: &CertificateRecord) -> String {
    match certificate.challenge_type.as_str() {
        "dns" => format!(" --dns {}", shell_quote(&certificate.dns_provider)),
        "http" => format!(" --webroot {}", shell_quote(&certificate.webroot_path)),
        "tls-alpn" => " --alpn".to_owned(),
        _ => String::new(),
    }
}

fn build_acme_server_args(certificate: &CertificateRecord) -> String {
    if certificate.acme_server.trim().is_empty() {
        String::new()
    } else {
        format!(" --server {}", shell_quote(&certificate.acme_server))
    }
}

fn build_key_type_args(certificate: &CertificateRecord) -> String {
    if certificate.key_algorithm == "ecc" {
        " --ecc".to_owned()
    } else {
        String::new()
    }
}

fn build_reload_args(certificate: &CertificateRecord) -> String {
    if certificate.reload_command.trim().is_empty() {
        String::new()
    } else {
        format!(" --reloadcmd {}", shell_quote(&certificate.reload_command))
    }
}

fn resolve_acme_sh_bin() -> String {
    let env_bin = std::env::var("ACME_SH_BIN").ok();
    if let Some(value) = env_bin {
        if !value.trim().is_empty() {
            return shell_quote(&value);
        }
    }

    let default_home = std::env::var("HOME").unwrap_or_else(|_| "/root".to_owned());
    let bundled_path = format!("{default_home}/.acme.sh/acme.sh");
    if Path::new(&bundled_path).exists() {
        return shell_quote(&bundled_path);
    }

    "acme.sh".to_owned()
}

async fn run_shell(command: String) -> Result<String> {
    let output = Command::new("sh")
        .arg("-lc")
        .arg(command)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|error| anyhow!(error.to_string()))?;

    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
    let combined = format!("{}\n{}", stdout, stderr).trim().to_owned();

    if output.status.success() {
        Ok(if combined.is_empty() {
            "命令执行成功".to_owned()
        } else {
            combined
        })
    } else {
        Err(anyhow!(if combined.is_empty() {
            format!("shell command failed with status {}", output.status)
        } else {
            combined
        }))
    }
}

fn render_template(certificate: &CertificateRecord, template: &str) -> String {
    template
        .replace("{primary_domain}", &certificate.primary_domain)
        .replace("{domains}", &certificate.domains.join(","))
        .replace("{email}", &certificate.contact_email)
        .replace("{challenge_type}", &certificate.challenge_type)
        .replace("{dns_provider}", &certificate.dns_provider)
        .replace("{acme_server}", &certificate.acme_server)
        .replace("{key_algorithm}", &certificate.key_algorithm)
        .replace("{webroot_path}", &certificate.webroot_path)
        .replace("{reload_command}", &certificate.reload_command)
        .replace("{install_dir}", &certificate.install_dir)
        .replace("{cert_path}", &certificate.cert_path)
        .replace("{key_path}", &certificate.key_path)
        .replace("{fullchain_path}", &certificate.fullchain_path)
}

fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\"'\"'"))
}
