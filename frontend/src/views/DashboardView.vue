<script setup lang="ts">
import { onMounted, ref } from "vue";
import { ElMessage } from "element-plus";

import { fetchDashboard, runCertificateAction } from "../api/client";
import StatusTag from "../components/StatusTag.vue";
import SummaryCard from "../components/SummaryCard.vue";
import type { DashboardResponse } from "../types/api";

const loading = ref(false);
const data = ref<DashboardResponse>({
  summary: {
    total_certificates: 0,
    healthy_certificates: 0,
    expiring_soon: 0,
    running_tasks: 0
  },
  certificates: [],
  recent_tasks: []
});

async function loadDashboard() {
  loading.value = true;
  try {
    data.value = await fetchDashboard();
  } catch (error) {
    ElMessage.error((error as Error).message);
  } finally {
    loading.value = false;
  }
}

async function runAction(id: number, action: "issue" | "renew") {
  try {
    const response = await runCertificateAction(id, action);
    ElMessage.success(response.message);
    await loadDashboard();
  } catch (error) {
    ElMessage.error((error as Error).message);
  }
}

onMounted(() => {
  void loadDashboard();
});
</script>

<template>
  <div class="page-stack" v-loading="loading">
    <section class="hero-panel">
      <div>
        <span class="page-eyebrow">Operations</span>
        <h3>SSL 全局态势</h3>
        <p>前端负责配置与观测，实际申请/续签动作由 Rust 后端任务接口触发。</p>
      </div>
      <el-button type="primary" plain @click="loadDashboard">刷新数据</el-button>
    </section>

    <section class="summary-grid">
      <SummaryCard title="证书总数" :value="data.summary.total_certificates" hint="已录入系统的证书配置" />
      <SummaryCard title="健康证书" :value="data.summary.healthy_certificates" hint="最近任务执行成功" />
      <SummaryCard title="15 天内到期" :value="data.summary.expiring_soon" hint="建议优先安排续签" />
      <SummaryCard title="运行中任务" :value="data.summary.running_tasks" hint="后台异步任务队列" />
    </section>

    <el-card shadow="never">
      <template #header>
        <div class="card-header">
          <span>证书概览</span>
        </div>
      </template>
      <el-table :data="data.certificates" stripe>
        <el-table-column prop="primary_domain" label="主域名" min-width="180" />
        <el-table-column label="域名列表" min-width="220">
          <template #default="{ row }">
            <span>{{ row.domains.join(", ") }}</span>
          </template>
        </el-table-column>
        <el-table-column prop="provider_type" label="执行器" width="120" />
        <el-table-column label="状态" width="120">
          <template #default="{ row }">
            <StatusTag :status="row.last_status" />
          </template>
        </el-table-column>
        <el-table-column prop="expires_at" label="到期时间" min-width="180" />
        <el-table-column label="操作" width="220" fixed="right">
          <template #default="{ row }">
            <div class="table-actions">
              <el-button link type="primary" @click="runAction(row.id, 'issue')">申请</el-button>
              <el-button link type="warning" @click="runAction(row.id, 'renew')">续签</el-button>
              <router-link :to="`/certificates/${row.id}`">配置</router-link>
            </div>
          </template>
        </el-table-column>
      </el-table>
    </el-card>

    <el-card shadow="never">
      <template #header>
        <div class="card-header">
          <span>最近任务</span>
        </div>
      </template>
      <div class="task-list">
        <article v-for="task in data.recent_tasks" :key="task.id" class="task-card">
          <div class="task-card__meta">
            <strong>#{{ task.id }}</strong>
            <span>证书 ID {{ task.certificate_id }}</span>
            <StatusTag :status="task.status" />
          </div>
          <div class="task-card__detail">
            <span>动作：{{ task.action }}</span>
            <span>开始：{{ task.started_at }}</span>
            <span>结束：{{ task.finished_at ?? "-" }}</span>
          </div>
          <pre v-if="task.error_message" class="task-log task-log--error">{{ task.error_message }}</pre>
          <pre v-else-if="task.log_output" class="task-log">{{ task.log_output }}</pre>
        </article>
      </div>
    </el-card>
  </div>
</template>
