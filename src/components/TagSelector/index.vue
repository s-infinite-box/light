<template>
  <div class="tag-selector">
    <el-select
      v-model="selectedTags"
      multiple
      filterable
      remote
      reserve-keyword
      placeholder="请选择标签"
      :remote-method="searchTags"
      :loading="loading"
      class="w-full"
      @change="handleTagChange"
    >
      <el-option
        v-for="tag in availableTags"
        :key="tag.id"
        :label="tag.name"
        :value="tag.id"
      >
        <div class="flex items-center justify-between w-full">
          <div class="flex items-center gap-2">
            <div 
              class="w-3 h-3 rounded-full"
              :style="{ backgroundColor: tag.value || '#409EFF' }"
            />
            <span>{{ tag.name }}</span>
          </div>
        </div>
      </el-option>
      
      <!-- 快速新建标签选项 -->
      <el-option
        v-if="searchKeyword && !hasExactMatch"
        :value="'__create__'"
        :label="`创建标签: ${searchKeyword}`"
        class="create-option"
      >
        <div class="flex items-center gap-2 text-primary">
          <el-icon><Plus /></el-icon>
          <span>创建标签: "{{ searchKeyword }}"</span>
        </div>
      </el-option>
    </el-select>
    
    <!-- 已选标签显示 -->
    <div v-if="selectedTagsData.length > 0" class="selected-tags mt-2">
      <el-tag
        v-for="tag in selectedTagsData"
        :key="tag.id"
        :color="tag.value || '#409EFF'"
        :style="{ 
          color: getContrastColor(tag.value || '#409EFF'),
          border: `1px solid ${tag.value || '#409EFF'}`
        }"
        size="default"
        closable
        round
        @close="removeTag(tag.id)"
      >
        {{ tag.name }}
      </el-tag>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, watch, onMounted } from "vue";
import { getDict, createDict, type DictModel } from "@/api/password";
import { message } from "@/utils/message";
import { Plus } from "@element-plus/icons-vue";

// Props 定义
interface Props {
  modelValue: string[]; // 选中的标签ID数组
  placeholder?: string;
  disabled?: boolean;
}

// Emits 定义
interface Emits {
  (e: "update:modelValue", value: string[]): void;
  (e: "change", value: string[], tags: DictModel[]): void;
}

const props = withDefaults(defineProps<Props>(), {
  placeholder: "请选择标签",
  disabled: false
});

const emit = defineEmits<Emits>();

// 响应式数据
const loading = ref(false);
const searchKeyword = ref("");
const availableTags = ref<DictModel[]>([]);
const allTags = ref<DictModel[]>([]);

// 计算属性
const selectedTags = computed({
  get: () => props.modelValue,
  set: (value: string[]) => {
    emit("update:modelValue", value);
  }
});

// 获取已选标签的完整数据
const selectedTagsData = computed(() => {
  return allTags.value.filter(tag => selectedTags.value.includes(tag.id));
});

// 检查是否有完全匹配的标签
const hasExactMatch = computed(() => {
  return availableTags.value.some(tag => 
    tag.name.toLowerCase() === searchKeyword.value.toLowerCase()
  );
});

// 获取对比色（用于标签文字颜色）
function getContrastColor(hexColor: string): string {
  if (!hexColor) return '#000000';
  
  const color = hexColor.replace('#', '');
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
  
  const brightness = (r * 299 + g * 587 + b * 114) / 1000;
  return brightness > 128 ? '#000000' : '#ffffff';
}

// 加载所有标签
const loadAllTags = async () => {
  try {
    loading.value = true;
    const res = await getDict("tag");
    allTags.value = res.data || [];
    availableTags.value = allTags.value;
  } catch (err) {
    // 错误已由统一错误处理器处理，这里只需要设置默认值
    allTags.value = [];
    availableTags.value = [];
  } finally {
    loading.value = false;
  }
};

// 搜索标签
const searchTags = async (query: string) => {
  searchKeyword.value = query;
  
  if (!query) {
    availableTags.value = allTags.value;
    return;
  }
  
  // 本地过滤
  availableTags.value = allTags.value.filter(tag =>
    tag.name.toLowerCase().includes(query.toLowerCase())
  );
};

// 处理标签选择变化
const handleTagChange = async (value: string[]) => {
  // 检查是否选择了创建新标签选项
  if (value.includes("__create__")) {
    await createNewTag();
    return;
  }
  
  emit("update:modelValue", value);
  emit("change", value, selectedTagsData.value);
};

// 创建新标签
const createNewTag = async () => {
  if (!searchKeyword.value.trim()) {
    message("请输入标签名称", { type: "warning" });
    return;
  }
  
  try {
    loading.value = true;
    
    // 创建新标签
    const res = await createDict({
      name: searchKeyword.value.trim(),
      type: "tag",
      value: "#409EFF" // 默认颜色
    });
    
    const newTag = res.data;
    
    // 更新标签列表
    allTags.value.push(newTag);
    availableTags.value = allTags.value;
    
    // 自动选中新创建的标签
    const newSelectedTags = [...selectedTags.value, newTag.id];
    emit("update:modelValue", newSelectedTags);
    emit("change", newSelectedTags, selectedTagsData.value);
    
    // 清空搜索关键词
    searchKeyword.value = "";
    
    message("标签创建成功", { type: "success" });
  } catch (err) {
    // 错误已由统一错误处理器处理
  } finally {
    loading.value = false;
  }
};

// 移除标签
const removeTag = (tagId: string) => {
  const newSelectedTags = selectedTags.value.filter(id => id !== tagId);
  emit("update:modelValue", newSelectedTags);
  emit("change", newSelectedTags, selectedTagsData.value);
};

// 监听 modelValue 变化，更新选中标签数据
watch(
  () => props.modelValue,
  () => {
    emit("change", selectedTags.value, selectedTagsData.value);
  }
);

// 组件挂载时加载标签
onMounted(() => {
  loadAllTags();
});

// 暴露方法给父组件
defineExpose({
  loadAllTags,
  searchTags
});
</script>

<style scoped>
.tag-selector {
  width: 100%;
}

.selected-tags {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.create-option {
  font-style: italic;
}

:deep(.el-select__tags) {
  max-width: 100%;
}

:deep(.el-tag) {
  margin: 2px;
}
</style>