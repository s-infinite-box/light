<script setup lang="ts">
import { ref, reactive, onMounted, computed, watchEffect } from "vue";
import { createPassword, updatePassword, getDict, type DictModel, type PasswordCreateRequest } from "@/api/password";
import { message } from "@/utils/message";
import { View, Hide, Refresh } from "@element-plus/icons-vue";
import TagSelector from "@/components/TagSelector/index.vue";

// 声明 props 类型
export interface FormProps {
  formData: {
    id?: string;
    username: string;
    password: string;
    category: string;
    tags?: string[]; // 添加标签字段
  };
  isEdit: boolean;
}

// 声明 props 默认值
const props = withDefaults(defineProps<FormProps>(), {
  formData: () => ({ username: "", password: "", category: "", tags: [] }),
  isEdit: false
});

// 表单数据 - 使用响应式对象，确保与props同步
const formData = reactive({ ...props.formData });
const formRef = ref();
const showPassword = ref(false);
const categoryOptions = ref<DictModel[]>([]);

// 表单验证规则
const rules = {
  username: [
    { required: true, message: "请输入用户名", trigger: "blur" }
  ],
  password: [
    { required: true, message: "请输入密码", trigger: "blur" },
    { min: 6, message: "密码长度至少6位", trigger: "blur" }
  ],
  category: [
    { required: true, message: "请选择分类", trigger: "change" }
  ]
};

// 密码强度计算
const passwordStrength = computed(() => {
  const password = formData.password;
  if (!password) return { level: 0, text: "", color: "" };
  
  let score = 0;
  
  // 长度检查
  if (password.length >= 8) score += 25;
  if (password.length >= 12) score += 25;
  
  // 字符类型检查
  if (/[a-z]/.test(password)) score += 10;
  if (/[A-Z]/.test(password)) score += 10;
  if (/[0-9]/.test(password)) score += 20;
  if (/[^A-Za-z0-9]/.test(password)) score += 20;
  
  if (score < 30) return { level: score, text: "弱", color: "#f56c6c" };
  if (score < 60) return { level: score, text: "中", color: "#e6a23c" };
  if (score < 90) return { level: score, text: "强", color: "#67c23a" };
  return { level: score, text: "很强", color: "#409eff" };
});

// 生成随机密码
const generatePassword = () => {
  const chars = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!@#$%^&*";
  let password = "";
  for (let i = 0; i < 12; i++) {
    password += chars.charAt(Math.floor(Math.random() * chars.length));
  }
  formData.password = password;
};

// 处理标签变化
const handleTagChange = (tagIds: string[], tags: DictModel[]) => {
  formData.tags = tagIds;
  console.log("标签已更新:", tags);
};

// 加载分类选项
const loadCategories = async () => {
  try {
    const res = await getDict("category");
    categoryOptions.value = res.data || [];
  } catch (err) {
    // 错误已由统一错误处理器处理，这里只需要设置默认值
    categoryOptions.value = [];
  }
};

// 监听 props 变化，更新表单数据
watchEffect(() => {
  Object.assign(formData, props.formData);
  // 确保 tags 字段存在
  if (!formData.tags) {
    formData.tags = [];
  }
});

onMounted(() => {
  loadCategories();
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
    <el-form-item label="用户名" prop="username">
      <el-input
        v-model="formData.username"
        placeholder="请输入用户名"
        clearable
      />
    </el-form-item>
    
    <el-form-item label="密码" prop="password">
      <div class="w-full">
        <div class="flex gap-2 mb-2">
          <el-input
            v-model="formData.password"
            :type="showPassword ? 'text' : 'password'"
            placeholder="请输入密码"
            clearable
            class="flex-1"
          />
          <el-button @click="showPassword = !showPassword">
            <el-icon>
              <View v-if="!showPassword" />
              <Hide v-else />
            </el-icon>
          </el-button>
          <el-button @click="generatePassword">
            <el-icon>
              <Refresh />
            </el-icon>
            生成
          </el-button>
        </div>
        
        <!-- 密码强度指示器 -->
        <div v-if="formData.password" class="password-strength">
          <div class="flex items-center gap-2 text-sm">
            <span>密码强度:</span>
            <el-progress
              :percentage="passwordStrength.level"
              :color="passwordStrength.color"
              :show-text="false"
              :stroke-width="6"
              class="flex-1"
            />
            <span :style="{ color: passwordStrength.color }">
              {{ passwordStrength.text }}
            </span>
          </div>
        </div>
      </div>
    </el-form-item>
    
    <el-form-item label="分类" prop="category">
      <el-select
        v-model="formData.category"
        placeholder="请选择分类"
        clearable
        filterable
        class="w-full"
      >
        <el-option
          v-for="item in categoryOptions"
          :key="item.id"
          :label="item.name"
          :value="item.id"
        />
      </el-select>
    </el-form-item>
    
    <el-form-item label="标签" prop="tags">
      <TagSelector
        v-model="formData.tags"
        placeholder="请选择或创建标签"
        @change="handleTagChange"
      />
    </el-form-item>
  </el-form>
</template>

<style scoped>
.password-strength {
  margin-top: 8px;
}
</style>