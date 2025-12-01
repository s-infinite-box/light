<script setup lang="ts">
import { useColumns } from "./columns";
import { ref, onMounted } from "vue";
import { addDialog } from "@/components/ReDialog";
import TagForm from "./form.vue";
import { message } from "@/utils/message";
import { createDict, updateDict, type DictModel } from "@/api/password";
import { Search, Plus, Setting } from "@element-plus/icons-vue";

const {
  loading,
  columns,
  dataList,
  select,
  hideVal,
  tableSize,
  pagination,
  loadingConfig,
  paginationAlign,
  searchName,
  onChange,
  onSizeChange,
  onCurrentChange,
  onEdit,
  onDelete
} = useColumns();

// 设置编辑回调
onEdit.value = editTag;

const dialogFormVisible = ref(false);

// 新增标签
function createTag() {
  addDialog({
    width: "40%",
    title: "新增标签",
    contentRenderer: () => TagForm,
    props: {
      formData: {
        name: "",
        value: "#409EFF", // 默认颜色
        type: "tag"
      },
      isEdit: false
    },
    beforeSure: async (done, { options }) => {
      const formRef = options.contentRef?.value?.formRef;
      if (!formRef) return;
      
      try {
        await formRef.validate();
        const formData = options.props.formData;
        
        await createDict({
          name: formData.name,
          value: formData.value,
          type: "tag"
        });
        
        message("标签创建成功", { type: "success" });
        done(); // 关闭对话框
        onChange(); // 刷新列表
      } catch (err) {
        console.error("创建失败:", err);
        message("创建失败，请重试", { type: "error" });
      }
    }
  });
}

// 编辑标签
function editTag(row: DictModel) {
  addDialog({
    width: "40%",
    title: "编辑标签",
    contentRenderer: () => TagForm,
    props: {
      formData: {
        id: row.id,
        name: row.name,
        value: row.value || "#409EFF",
        type: "tag"
      },
      isEdit: true
    },
    beforeSure: async (done, { options }) => {
      const formRef = options.contentRef?.value?.formRef;
      if (!formRef) return;
      
      try {
        await formRef.validate();
        const formData = options.props.formData;
        
        await updateDict(formData.id, {
          name: formData.name,
          value: formData.value,
          type: "tag"
        });
        
        message("标签更新成功", { type: "success" });
        done(); // 关闭对话框
        onChange(); // 刷新列表
      } catch (err) {
        console.error("更新失败:", err);
        message("更新失败，请重试", { type: "error" });
      }
    }
  });
}

onMounted(() => {
  onChange(); // 初始加载数据
});
</script>

<template>
  <div class="password-management responsive-spacing">
    <!-- 条件查询 -->
    <div class="search-controls">
      <el-space wrap>
        <span class="tablet-up">标签名称</span>
        <el-input
          v-model="searchName"
          clearable
          class="inline-input"
          placeholder="请输入标签名称"
          @change="onChange"
        />
        <el-button type="primary" @click="onChange">
          <el-icon>
            <Search />
          </el-icon>
          <span class="tablet-up">搜索</span>
        </el-button>
      </el-space>
    </div>
    
    <!-- 操作按钮 -->
    <div class="action-buttons">
      <el-space wrap>
        <el-button type="primary" @click="createTag">
          <el-icon>
            <Plus />
          </el-icon>
          <span>新增标签</span>
        </el-button>
        <el-button plain @click="dialogFormVisible = true" class="desktop-only">
          <el-icon>
            <Setting />
          </el-icon>
          <span>表格设置</span>
        </el-button>
      </el-space>
    </div>
    
    <!-- 表格设置对话框 -->
    <el-dialog v-model="dialogFormVisible" title="表格设置" :modal="false">
      <el-space wrap>
        <p class="text-sm">
          多选：
          <el-radio-group v-model="select" size="small">
            <el-radio-button value="yes">是</el-radio-button>
            <el-radio-button value="no">否</el-radio-button>
          </el-radio-group>
        </p>
        <p class="text-sm">
          表格大小：
          <el-radio-group v-model="tableSize" size="small">
            <el-radio-button value="large">large</el-radio-button>
            <el-radio-button value="default">default</el-radio-button>
            <el-radio-button value="small">small</el-radio-button>
          </el-radio-group>
        </p>
        <p class="text-sm">
          分页大小：
          <el-radio-group v-model="pagination.size" size="small">
            <el-radio-button value="large">large</el-radio-button>
            <el-radio-button value="default">default</el-radio-button>
            <el-radio-button value="small">small</el-radio-button>
          </el-radio-group>
        </p>
        <p class="text-sm">
          分页的对齐方式：
          <el-radio-group v-model="paginationAlign" size="small">
            <el-radio-button value="right">right</el-radio-button>
            <el-radio-button value="center">center</el-radio-button>
            <el-radio-button value="left">left</el-radio-button>
          </el-radio-group>
        </p>
      </el-space>
    </el-dialog>
    
    <!-- 数据表格 -->
    <div class="pure-table">
      <pure-table
        border
        row-key="id"
        alignWhole="center"
        showOverflowTooltip
        :size="tableSize"
        :loading="loading"
        :loading-config="loadingConfig"
        :height="tableSize === 'small' ? 352 : 440"
        :data="
          dataList.slice(
            (pagination.currentPage - 1) * pagination.pageSize,
            pagination.currentPage * pagination.pageSize
          )
        "
        :columns="columns"
        :pagination="pagination"
        @page-size-change="onSizeChange"
        @page-current-change="onCurrentChange"
      />
    </div>
  </div>
</template>