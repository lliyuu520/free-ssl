export interface Summary {
  total_certificates: number;
  healthy_certificates: number;
  expiring_soon: number;
  running_tasks: number;
}

export interface CertificateRecord {
  id: number;
  primary_domain: string;
  domains: string[];
  contact_email: string;
  challenge_type: string;
  provider_type: "self_signed" | "shell" | "acme_sh" | string;
  acme_server: string;
  key_algorithm: string;
  dns_provider: string;
  webroot_path: string;
  reload_command: string;
  install_dir: string;
  issue_command: string;
  renew_command: string;
  cert_path: string;
  key_path: string;
  fullchain_path: string;
  auto_renew: boolean;
  last_status: string;
  last_error: string;
  last_issued_at: string | null;
  expires_at: string | null;
  created_at: string;
  updated_at: string;
}

export interface TaskRecord {
  id: number;
  certificate_id: number;
  action: string;
  status: string;
  started_at: string;
  finished_at: string | null;
  log_output: string;
  error_message: string;
}

export interface DashboardResponse {
  summary: Summary;
  certificates: CertificateRecord[];
  recent_tasks: TaskRecord[];
}

export interface CertificatePayload {
  primary_domain: string;
  domains: string[];
  contact_email: string;
  challenge_type: string;
  provider_type: "self_signed" | "shell" | "acme_sh" | string;
  acme_server: string;
  key_algorithm: string;
  dns_provider: string;
  webroot_path: string;
  reload_command: string;
  install_dir: string;
  issue_command: string;
  renew_command: string;
  cert_path: string;
  key_path: string;
  fullchain_path: string;
  auto_renew: boolean;
}
