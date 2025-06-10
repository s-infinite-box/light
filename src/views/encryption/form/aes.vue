<script setup lang="ts">
import { ref } from "vue";
// https://plus-pro-components.com/components/form.html
import "plus-pro-components/es/components/form/style/css";
import {
  type PlusColumn,
  type FieldValues,
  PlusForm
} from "plus-pro-components";
import { encryptRust, decryptRust } from "@/api/rust";

const state = ref<FieldValues>({
  status: "0",
  name: "",
  rate: 4,
  progress: 100,
  switch: true,
  time: new Date().toString(),
  endTime: []
  // img: 'https://fuss10.elemecdn.com/e/5d/4a731a90594a4af544c0c25941171jpeg.jpeg'
});

const rules = {
  name: [
    {
      required: true,
      message: "请输入名称"
    }
  ]
};

const columns: PlusColumn[] = [
  {
    label: "输入",
    width: 120,
    prop: "content",
    valueType: "input",
    editable: true
    // tooltip: "待处理内容"
  },
  {
    label: "结果",
    prop: "rlt",
    valueType: "input"
  }
];
/**
 * @values {FieldValues} - 是表单对象
 * @prop {PlusColumn} - 是列配置对象
 * */
const handleChange = (values: FieldValues, prop: PlusColumn) => {
  console.log(state, prop, "change");
};
const encrypt = () => {
  encryptRust(state.value.content + "")
    .then(message => {
      state.value.rlt = message;
    })
    .catch(error => {
      state.value.rlt = error;
    });
};
const decrypt = () => {
  decryptRust(state.value.content + "")
    .then(message => {
      state.value.rlt = message;
    })
    .catch(error => {
      state.value.rlt = error;
    });
};
</script>

<template>
  <PlusForm
    v-model="state"
    class="w-[450px] m-auto"
    :columns="columns"
    :rules="rules"
    label-position="right"
  >
    <template #footer="{}">
      <div style="margin: 0 auto">
        <el-button type="warning" @click="encrypt">加密</el-button>
        <el-button type="success" @click="decrypt">解密</el-button>
      </div>
    </template>
  </PlusForm>
</template>
