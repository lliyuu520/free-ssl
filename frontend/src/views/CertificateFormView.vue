<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import { ElMessage } from "element-plus";
import { useRoute, useRouter } from "vue-router";

import {
  createCertificate,
  fetchCertificate,
  runCertificateAction,
  updateCertificate
} from "../api/client";
import type { CertificatePayload } from "../types/api";

const route = useRoute();
const router = useRouter();
const loading = ref(false);
const submitting = ref(false);

const form = ref({
  primary_domain: "",
  domains_text: "",
  contact_email: "",
  challenge_type: "http",
  provider_type: "self_signed",
  acme_server: "letsencrypt",
  key_algorithm: "rsa",
  dns_provider: "",
  webroot_path: "/var/www/html",
  reload_command: "",
  install_dir: "",
  issue_command: "",
  renew_command: "",
  cert_path: "",
  key_path: "",
  fullchain_path: "",
  auto_renew: true
});

const isEdit = computed(() => Boolean(route.params.id));
const certificateId = computed(() => Number(route.params.id));
const usingAcmeSh = computed(() => form.value.provider_type === "acme_sh");
const usingShell = computed(() => form.value.provider_type === "shell");

function buildPayload(): CertificatePayload {
  const domains = form.value.domains_text
    .split(",")
    .map((item) => item.trim())
    .filter(Boolean);

  return {
    primary_domain: form.value.primary_domain.trim(),
    domains,
    contact_email: form.value.contact_email.trim(),
    challenge_type: form.value.challenge_type,
    provider_type: form.value.provider_type,
    acme_server: form.value.acme_server.trim(),
    key_algorithm: form.value.key_algorithm,
    dns_provider: form.value.dns_provider.trim(),
    webroot_path: form.value.webroot_path.trim(),
    reload_command: form.value.reload_command.trim(),
    install_dir: form.value.install_dir.trim(),
    issue_command: form.value.issue_command.trim(),
    renew_command: form.value.renew_command.trim(),
    cert_path: form.value.cert_path.trim(),
    key_path: form.value.key_path.trim(),
    fullchain_path: form.value.fullchain_path.trim(),
    auto_renew: form.value.auto_renew
  };
}

async function loadCertificate() {
  if (!isEdit.value) {
    return;
  }
  loading.value = true;
  try {
    const record = await fetchCertificate(certificateId.value);
    form.value = {
      primary_domain: record.primary_domain,
      domains_text: record.domains.join(", "),
      contact_email: record.contact_email,
      challenge_type: record.challenge_type,
      provider_type: record.provider_type,
      acme_server: record.acme_server,
      key_algorithm: record.key_algorithm,
      dns_provider: record.dns_provider,
      webroot_path: record.webroot_path,
      reload_command: record.reload_command,
      install_dir: record.install_dir,
      issue_command: record.issue_command,
      renew_command: record.renew_command,
      cert_path: record.cert_path,
      key_path: record.key_path,
      fullchain_path: record.fullchain_path,
      auto_renew: record.auto_renew
    };
  } catch (error) {
    ElMessage.error((error as Error).message);
  } finally {
    loading.value = false;
  }
}

async function submit() {
  submitting.value = true;
  try {
    const payload = buildPayload();
    const record = isEdit.value
      ? await updateCertificate(certificateId.value, payload)
      : await createCertificate(payload);
    ElMessage.success(isEdit.value ? "证书配置已更新" : "证书配置已创建");
    await router.push(`/certificates/${record.id}`);
  } catch (error) {
    ElMessage.error((error as Error).message);
  } finally {
    submitting.value = false;
  }
}

async function runAction(action: "issue" | "renew") {
  if (!isEdit.value) {
    ElMessage.warning("请先保存证书配置，再触发任务");
    return;
  }
  try {
    await runCertificateAction(certificateId.value, action);
    ElMessage.success(`任务已提交: ${action}`);
  } catch (error) {
    ElMessage.error((error as Error).message);
  }
}

watch(
  () => route.params.id,
  () => {
    form.value = {
      primary_domain: "",
      domains_text: "",
      contact_email: "",
      challenge_type: "http",
      provider_type: "self_signed",
      acme_server: "letsencrypt",
      key_algorithm: "rsa",
      dns_provider: "",
      webroot_path: "/var/www/html",
      reload_command: "",
      install_dir: "",
      issue_command: "",
      renew_command: "",
      cert_path: "",
      key_path: "",
      fullchain_path: "",
      auto_renew: true
    };
    void loadCertificate();
  }
);

onMounted(() => {
  void loadCertificate();
});
</script>

<template>
  <div class="page-stack" v-loading="loading">
    <el-card shadow="never">
      <template #header>
        <div class="card-header">
          <div>
            <span class="page-eyebrow">Certificate Form</span>
            <h3>{{ isEdit ? "编辑证书" : "新增证书" }}</h3>
          </div>
          <div class="toolbar">
            <el-button type="primary" plain @click="runAction('issue')">立即申请</el-button>
            <el-button type="warning" plain @click="runAction('renew')">立即续签</el-button>
          </div>
        </div>
      </template>

      <el-form label-position="top" class="certificate-form">
        <div class="form-grid">
          <el-form-item label="主域名">
            <el-input v-model="form.primary_domain" placeholder="example.com" />
          </el-form-item>
          <el-form-item label="联系邮箱">
            <el-input v-model="form.contact_email" placeholder="ops@example.com" />
          </el-form-item>
          <el-form-item label="域名列表" class="span-2">
            <el-input
              v-model="form.domains_text"
              type="textarea"
              :rows="3"
              placeholder="example.com, *.example.com"
            />
          </el-form-item>
          <el-form-item label="挑战类型">
            <el-select v-model="form.challenge_type">
              <el-option label="http" value="http" />
              <el-option label="dns" value="dns" />
              <el-option label="tls-alpn" value="tls-alpn" />
            </el-select>
          </el-form-item>
          <el-form-item label="执行器">
            <el-select v-model="form.provider_type">
              <el-option label="self_signed" value="self_signed" />
              <el-option label="acme_sh" value="acme_sh" />
              <el-option label="shell" value="shell" />
            </el-select>
          </el-form-item>
          <el-form-item label="ACME 服务端" v-if="usingAcmeSh">
            <el-select v-model="form.acme_server">
              <el-option label="Let's Encrypt" value="letsencrypt" />
              <el-option label="ZeroSSL" value="zerossl" />
              <el-option label="Buypass" value="buypass" />
            </el-select>
          </el-form-item>
          <el-form-item label="密钥算法" v-if="usingAcmeSh">
            <el-segmented
              v-model="form.key_algorithm"
              :options="[
                { label: 'RSA', value: 'rsa' },
                { label: 'ECC', value: 'ecc' }
              ]"
            />
          </el-form-item>
          <el-form-item label="DNS 提供商标识">
            <el-input v-model="form.dns_provider" placeholder="aliyun / cloudflare / route53" />
          </el-form-item>
          <el-form-item label="自动续签">
            <el-switch v-model="form.auto_renew" />
          </el-form-item>
          <el-form-item label="安装目录" class="span-2">
            <el-input v-model="form.install_dir" placeholder="/data/certificates/example.com" />
          </el-form-item>
          <el-alert
            v-if="usingAcmeSh"
            class="span-2"
            title="acme.sh 模式会由后端自动拼接命令。HTTP 挑战当前默认使用 /var/www/html，DNS 挑战会读取 dns_provider。"
            type="info"
            :closable="false"
          />
          <el-form-item
            label="HTTP Webroot"
            class="span-2"
            v-if="usingAcmeSh && form.challenge_type === 'http'"
          >
            <el-input v-model="form.webroot_path" placeholder="/var/www/html" />
          </el-form-item>
          <el-form-item label="签发后 Reload 命令" class="span-2" v-if="usingAcmeSh">
            <el-input
              v-model="form.reload_command"
              type="textarea"
              :rows="3"
              placeholder="systemctl reload nginx"
            />
          </el-form-item>
          <el-form-item label="申请命令（shell）" class="span-2" v-if="usingShell">
            <el-input
              v-model="form.issue_command"
              type="textarea"
              :rows="4"
              placeholder="acme.sh --issue -d {primary_domain} --fullchain-file {fullchain_path}"
            />
          </el-form-item>
          <el-form-item label="续签命令（shell）" class="span-2" v-if="usingShell">
            <el-input
              v-model="form.renew_command"
              type="textarea"
              :rows="4"
              placeholder="acme.sh --renew -d {primary_domain} --fullchain-file {fullchain_path}"
            />
          </el-form-item>
          <el-form-item label="证书文件路径" class="span-2">
            <el-input v-model="form.cert_path" placeholder="/etc/ssl/example/cert.pem" />
          </el-form-item>
          <el-form-item label="私钥文件路径" class="span-2">
            <el-input v-model="form.key_path" placeholder="/etc/ssl/example/privkey.pem" />
          </el-form-item>
          <el-form-item label="完整链文件路径" class="span-2">
            <el-input v-model="form.fullchain_path" placeholder="/etc/ssl/example/fullchain.pem" />
          </el-form-item>
        </div>
        <div class="form-actions">
          <el-button type="primary" :loading="submitting" @click="submit">保存配置</el-button>
          <el-button @click="router.push('/certificates')">返回列表</el-button>
        </div>
      </el-form>
    </el-card>
  </div>
</template>
