<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { ElMessage } from "element-plus";

import { fetchCertificates, runCertificateAction } from "../api/client";
import StatusTag from "../components/StatusTag.vue";
import type { CertificateRecord } from "../types/api";

const loading = ref(false);
const query = ref("");
const certificates = ref<CertificateRecord[]>([]);

const filteredCertificates = computed(() => {
  const keyword = query.value.trim().toLowerCase();
  if (!keyword) {
    return certificates.value;
  }
  return certificates.value.filter((item) => {
    return (
      item.primary_domain.toLowerCase().includes(keyword) ||
      item.domains.some((domain) => domain.toLowerCase().includes(keyword))
    );
  });
});

async function loadCertificates() {
  loading.value = true;
  try {
    certificates.value = await fetchCertificates();
  } catch (error) {
    ElMessage.error((error as Error).message);
  } finally {
    loading.value = false;
  }
}

async function runAction(id: number, action: "issue" | "renew") {
  try {
    await runCertificateAction(id, action);
    ElMessage.success(`任务已提交: ${action}`);
    await loadCertificates();
  } catch (error) {
    ElMessage.error((error as Error).message);
  }
}

onMounted(() => {
  void loadCertificates();
});
</script>

<template>
  <div class="page-stack" v-loading="loading">
    <el-card shadow="never">
      <template #header>
        <div class="card-header">
          <span>证书清单</span>
          <div class="toolbar">
            <el-input v-model="query" clearable placeholder="搜索域名" style="width: 220px" />
            <router-link to="/certificates/new">
              <el-button type="primary">新增证书</el-button>
            </router-link>
          </div>
        </div>
      </template>
      <el-table :data="filteredCertificates" stripe>
        <el-table-column prop="primary_domain" label="主域名" min-width="180" />
        <el-table-column label="域名列表" min-width="220">
          <template #default="{ row }">
            {{ row.domains.join(", ") }}
          </template>
        </el-table-column>
        <el-table-column prop="challenge_type" label="挑战类型" width="120" />
        <el-table-column prop="provider_type" label="执行器" width="120" />
        <el-table-column label="状态" width="120">
          <template #default="{ row }">
            <StatusTag :status="row.last_status" />
          </template>
        </el-table-column>
        <el-table-column prop="expires_at" label="到期时间" min-width="180" />
        <el-table-column label="操作" width="240" fixed="right">
          <template #default="{ row }">
            <div class="table-actions">
              <router-link :to="`/certificates/${row.id}`">编辑</router-link>
              <el-button link type="primary" @click="runAction(row.id, 'issue')">申请</el-button>
              <el-button link type="warning" @click="runAction(row.id, 'renew')">续签</el-button>
            </div>
          </template>
        </el-table-column>
      </el-table>
    </el-card>
  </div>
</template>
