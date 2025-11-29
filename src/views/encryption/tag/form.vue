<script setup lang="ts">
import { ref, reactive, watchEffect } from "vue";
import { type DictCreateRequest } from "@/api/password";

// 声明 props 类型
export interface FormProps {
  formData: {
    id?: string;
    name: string;
    value: string; // 颜色值
    type: string;
  };
  isEdit: boolean;
}

// 声明 props 默认值
const props = withDefaults(defineProps<FormProps>(), {
  formData: () => ({ name: "", value: "#409EFF", type: "tag" }),
  isEdit: false
});

// 表单数据 - 使用响应式对象，确保与props同步
const formData = reactive({ ...props.formData });
const formRef = ref();

// 预设颜色选项 - 为标签提供更丰富的颜色选择
const presetColors = [
  "#409EFF", // 蓝色
  "#67C23A", // 绿色
  "#E6A23C", // 橙色
  "#F56C6C", // 红色
  "#909399", // 灰色
  "#9C27B0", // 紫色
  "#FF9800", // 深橙色
  "#4CAF50", // 深绿色
  "#2196F3", // 深蓝色
  "#FF5722", // 深红色
  "#795548", // 棕色
  "#607D8B", // 蓝灰色
  "#E91E63", // 粉红色
  "#00BCD4", // 青色
  "#FFEB3B", // 黄色
  "#8BC34A", // 浅绿色
  "#FF6B6B", // 珊瑚红
  "#4ECDC4", // 薄荷绿
  "#45B7D1", // 天空蓝
  "#96CEB4", // 薄荷色
  "#FFEAA7", // 香草色
  "#DDA0DD"  // 梅花色
];

// 表单验证规则
const rules = {
  name: [
    { required: true, message: "请输入标签名称", trigger: "blur" },
    { min: 1, max: 20, message: "标签名称长度在1到20个字符", trigger: "blur" }
  ],
  value: [
    { required: true, message: "请选择颜色", trigger: "change" }
  ]
};

// 监听 props 变化，更新表单数据
watchEffect(() => {
  Object.assign(formData, props.formData);
});

// 暴露表单引用给父组件
defineExpose({
  formRef
});
</script>

<template>
  <el-form
    ref="formRef"
    :model="formData"
    :rules="rules"
    label-width="80px"
    label-position="left"
  >
    <el-form-item label="标签名称" prop="name">
      <el-input
        v-model="formData.name"
        placeholder="请输入标签名称"
        clearable
        maxlength="20"
        show-word-limit
      />
    </el-form-item>
    
    <el-form-item label="颜色标识" prop="value">
      <div class="w-full">
        <div class="flex items-center gap-3 mb-3">
          <el-color-picker
            v-model="formData.value"
            :predefine="presetColors"
            show-alpha
          />
          <div class="flex items-center gap-2">
            <span class="text-sm text-gray-600">预览:</span>
            <el-tag 
              :color="formData.value" 
              :style="{ 
                color: getContrastColor(formData.value),
                border: `1px solid ${formData.value}`
              }"
              size="default"
              round
            >
              {{ formData.name || '标签名称' }}
            </el-tag>
          </div>
        </div>
        
        <!-- 预设颜色快速选择 -->
        <div class="preset-colors">
          <span class="text-sm text-gray-600 mb-2 block">快速选择:</span>
          <div class="flex flex-wrap gap-2">
            <div
              v-for="color in presetColors"
              :key="color"
              class="color-item"
              :class="{ active: formData.value === color }"
              :style="{ backgroundColor: color }"
              @click="formData.value = color"
            />
          </div>
        </div>
      </div>
    </el-form-item>
    
    <el-form-item label="描述" prop="description">
      <el-input
        v-model="formData.description"
        type="textarea"
        :rows="3"
        placeholder="请输入标签描述（可选）"
        maxlength="200"
        show-word-limit
      />
    </el-form-item>
  </el-form>
</template>

<script lang="ts">
// 获取对比色（用于标签文字颜色）
function getContrastColor(hexColor: string): string {
  if (!hexColor) return '#000000';
  
  // 移除 # 号
  const color = hexColor.replace('#', '');
  
  // 处理短格式颜色值
  let r, g, b;
  if (color.length === 3) {
    r = parseInt(color[0] + color[0], 16);
    g = parseInt(color[1] + color[1], 16);
    b = parseInt(color[2] + color[2], 16);
  } else if (color.length >= 6) {
    r = parseInt(color.substr(0, 2), 16);
    g = parseInt(color.substr(2, 2), 16);
    b = parseInt(color.substr(4, 2), 16);
  } else {
    return '#000000';
  }
  
  // 计算亮度
  const brightness = (r * 299 + g * 587 + b * 114) / 1000;
  
  // 根据亮度返回黑色或白色
  return brightness > 128 ? '#000000' : '#ffffff';
}

export { getContrastColor };
</script>

<style scoped>
.preset-colors {
  margin-top: 12px;
}

.color-item {
  width: 28px;
  height: 28px;
  border-radius: 50%;
  cursor: pointer;
  border: 2px solid transparent;
  transition: all 0.2s;
  position: relative;
}

.color-item:hover {
  transform: scale(1.1);
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.15);
}

.color-item.active {
  border-color: #409EFF;
  box-shadow: 0 0 0 2px rgba(64, 158, 255, 0.2);
}

.color-item.active::after {
  content: '✓';
  position: absolute;
  top: 50%;
  left: 50%;
  transform: translate(-50%, -50%);
  color: white;
  font-size: 12px;
  font-weight: bold;
  text-shadow: 0 0 2px rgba(0, 0, 0, 0.5);
}
</style>