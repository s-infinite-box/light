<script setup lang="ts">
defineOptions({
  name: "Welcome"
});

import { RouteRecordNormalized, useRouter } from "vue-router";

const checkRRshow = (rr: RouteRecordNormalized) => {
  // 名字为空/404的路由，不显示
  if (!rr.name || rr.name === "pathMatch" || rr.name === "Home") {
    return false;
  }
  // showLink 明确为false
  if (rr.meta && rr.meta.showLink === false) {
    return false;
  }
  // 只显示第一层路由
  return rr.path.lastIndexOf("/") == 0;
};

const router = useRouter();
</script>

<template>
  <h1>mh-light</h1>
  <div v-for="rr in router.getRoutes().filter(checkRRshow)" :key="rr.name">
    <el-button @click="router.push({ name: rr.name })">
      {{ rr.meta.title }}
    </el-button>
  </div>
</template>
