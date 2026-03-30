import type {
  CertificatePayload,
  CertificateRecord,
  DashboardResponse,
  TaskRecord
} from "../types/api";

const API_BASE = import.meta.env.VITE_API_BASE_URL ?? "";

async function request<T>(path: string, init?: RequestInit): Promise<T> {
  const response = await fetch(`${API_BASE}${path}`, {
    headers: {
      "Content-Type": "application/json"
    },
    ...init
  });

  if (!response.ok) {
    const data = (await response.json().catch(() => null)) as { message?: string } | null;
    throw new Error(data?.message ?? `request failed: ${response.status}`);
  }

  return (await response.json()) as T;
}

export function fetchDashboard() {
  return request<DashboardResponse>("/api/dashboard");
}

export function fetchCertificates() {
  return request<CertificateRecord[]>("/api/certificates");
}

export function fetchCertificate(id: number) {
  return request<CertificateRecord>(`/api/certificates/${id}`);
}

export function createCertificate(payload: CertificatePayload) {
  return request<CertificateRecord>("/api/certificates", {
    method: "POST",
    body: JSON.stringify(payload)
  });
}

export function updateCertificate(id: number, payload: CertificatePayload) {
  return request<CertificateRecord>(`/api/certificates/${id}`, {
    method: "PUT",
    body: JSON.stringify(payload)
  });
}

export function runCertificateAction(id: number, action: "issue" | "renew") {
  return request<{ message: string; task_id: number }>(`/api/certificates/${id}/actions/${action}`, {
    method: "POST"
  });
}

export function fetchTasks() {
  return request<TaskRecord[]>("/api/tasks");
}
