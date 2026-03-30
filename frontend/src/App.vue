<script setup lang="ts">
import { computed } from "vue";
import { useRoute, useRouter } from "vue-router";

const route = useRoute();
const router = useRouter();

const activeMenu = computed(() => {
  if (route.path.startsWith("/certificates")) {
    return "/certificates";
  }
  return "/";
});

function handleSelect(index: string) {
  void router.push(index);
}
</script>

<template>
  <el-container class="app-shell">
    <el-aside class="app-shell__aside" width="260px">
      <div class="brand-block">
        <span class="brand-block__eyebrow">Rust API + Vue Console</span>
        <h1>SSL Admin</h1>
        <p>证书申请、续签、状态跟踪与任务日志。</p>
      </div>
      <el-menu :default-active="activeMenu" class="app-menu" @select="handleSelect">
        <el-menu-item index="/">控制台</el-menu-item>
        <el-menu-item index="/certificates">证书管理</el-menu-item>
        <el-menu-item index="/certificates/new">新增证书</el-menu-item>
      </el-menu>
    </el-aside>
    <el-container>
      <el-header class="app-shell__header">
        <div>
          <span class="app-shell__header-label">Web Admin</span>
          <h2>{{ route.name === "dashboard" ? "控制台" : route.name === "certificates" ? "证书管理" : "证书配置" }}</h2>
        </div>
      </el-header>
      <el-main class="app-shell__main">
        <router-view />
      </el-main>
    </el-container>
  </el-container>
</template>
