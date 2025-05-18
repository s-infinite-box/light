<script setup lang="ts">
import { reactive, Ref } from "vue";
import type { PaginationProps } from "@pureadmin/table";

const props = defineProps<{
  select?: Ref<string>;
  hideVal?: Ref<string>;
  tableSize?: Ref<string>;
  pagination?: Ref<PaginationProps>;
  paginationAlign?: Ref<string>;
  onChange1?: (val: number) => void;
}>();
</script>

<template>
  <el-space class="float-right mb-4">
    <p class="text-sm">多选：</p>
    <el-radio-group v-model="props.select" size="small">
      <el-radio-button value="yes">是</el-radio-button>
      <el-radio-button value="no">否</el-radio-button>
    </el-radio-group>
    <el-divider direction="vertical" />
    <p class="text-sm">动态列：</p>
    <el-radio-group v-model="props.hideVal" size="small">
      <el-radio-button value="nohide">不隐藏</el-radio-button>
      <el-radio-button value="hideDate">隐藏日期</el-radio-button>
      <el-radio-button value="hideName">隐藏姓名</el-radio-button>
      <el-radio-button value="hideAddress">隐藏地址</el-radio-button>
    </el-radio-group>
    <el-divider direction="vertical" />
    <p class="text-sm">表格大小：</p>
    <el-radio-group v-model="props.tableSize" size="small">
      <el-radio-button value="large">large</el-radio-button>
      <el-radio-button value="default">default</el-radio-button>
      <el-radio-button value="small">small</el-radio-button>
    </el-radio-group>
    <el-divider direction="vertical" />
    <p class="text-sm">分页大小：</p>
    <el-radio-group
      v-model="props.pagination.size"
      size="small"
      @change="props.onChange1"
    >
      <el-radio-button value="large">large</el-radio-button>
      <el-radio-button value="default">default</el-radio-button>
      <el-radio-button value="small">small</el-radio-button>
    </el-radio-group>
    <el-divider direction="vertical" />
    <p class="text-sm">分页的对齐方式：</p>
    <el-radio-group v-model="paginationAlign" size="small">
      <el-radio-button value="right">right</el-radio-button>
      <el-radio-button value="center">center</el-radio-button>
      <el-radio-button value="left">left</el-radio-button>
    </el-radio-group>
  </el-space>
</template>
