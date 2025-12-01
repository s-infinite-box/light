<script setup lang="ts">
import { useColumns } from "./columns";
import { ref, onMounted } from "vue";
import { addDialog } from "@/components/ReDialog";
import create from "./create.vue";
import { message } from "@/utils/message";
import { 
  getDict, 
  createPassword, 
  updatePassword, 
  createPasswordTags, 
  updatePasswordTags, 
  getPasswordTags,
  type DictModel 
} from "@/api/password";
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
  username,
  category,
  onChange,
  onSizeChange,
  onCurrentChange,
  onEdit,
  onDelete
} = useColumns();

// 设置编辑回调
onEdit.value = editPasswd;

const dialogFormVisible = ref(false);
const categoryOptions = ref<DictModel[]>([]);

// 获取分类选项
const loadCategories = async () => {
  try {
    const res = await getDict("category");
    categoryOptions.value = res.data || [];
  } catch (err) {
    console.error("加载分类失败:", err);
  }
};

// 新增密码
function createPasswd() {
  addDialog({
    width: "40%",
    title: "新增密码",
    contentRenderer: () => create,
    props: {
      formData: {
        username: "",
        password: "",
        category: "",
        tags: []
      },
      isEdit: false
    },
    beforeSure: async (done, { options }) => {
      const formRef = options.contentRef?.value?.formRef;
      if (!formRef) return;
      
      try {
        await formRef.validate();
        const formData = options.props.formData;
        
        // 创建密码
        const passwordRes = await createPassword({
          username: formData.username,
          password: formData.password,
          category: formData.category
        });
        
        // 如果有标签，创建标签关联
        if (formData.tags && formData.tags.length > 0) {
          await createPasswordTags(passwordRes.data.id, formData.tags);
        }
        
        message("密码创建成功", { type: "success" });
        done(); // 关闭对话框
        onChange(); // 刷新列表
      } catch (err) {
        console.error("创建失败:", err);
        message("创建失败，请重试", { type: "error" });
      }
    }
  });
}

// 编辑密码
async function editPasswd(row: any) {
  try {
    // 获取密码的关联标签
    const passwordTags = await getPasswordTags(row.id);
    const tagIds = passwordTags.map(tag => tag.id);
    
    addDialog({
      width: "40%",
      title: "编辑密码",
      contentRenderer: () => create,
      props: {
        formData: {
          id: row.id,
          username: row.username,
          password: row.password,
          category: row.category,
          tags: tagIds
        },
        isEdit: true
      },
      beforeSure: async (done, { options }) => {
        const formRef = options.contentRef?.value?.formRef;
        if (!formRef) return;
        
        try {
          await formRef.validate();
          const formData = options.props.formData;
          
          // 更新密码基本信息
          await updatePassword(formData.id, {
            username: formData.username,
            password: formData.password,
            category: formData.category
          });
          
          // 更新标签关联
          await updatePasswordTags(formData.id, formData.tags || []);
          
          message("密码更新成功", { type: "success" });
          done(); // 关闭对话框
          onChange(); // 刷新列表
        } catch (err) {
          console.error("更新失败:", err);
          message("更新失败，请重试", { type: "error" });
        }
      }
    });
  } catch (err) {
    console.error("加载密码标签失败:", err);
    message("加载密码信息失败", { type: "error" });
  }
}

onMounted(() => {
  loadCategories();
});
</script>

<template>
  <div class="password-management responsive-spacing">
    <!-- 条件查询 -->
    <div class="search-controls">
      <el-space wrap>
        <span class="tablet-up">用户名</span>
        <el-input
          v-model="username"
          clearable
          class="inline-input"
          placeholder="请输入用户名"
          @change="onChange"
        />
        <span class="tablet-up">分类</span>
        <el-select
          v-model="category"
          clearable
          filterable
          placeholder="请选择分类"
          style="width: 240px"
          @change="onChange"
        >
          <el-option
            v-for="item in categoryOptions"
            :key="item.id"
            :label="item.name"
            :value="item.id"
          />
        </el-select>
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
        <el-button type="primary" @click="createPasswd">
          <el-icon>
            <Plus />
          </el-icon>
          <span>新增密码</span>
        </el-button>
        <el-button plain @click="dialogFormVisible = true" class="desktop-only">
          <el-icon>
            <Setting />
          </el-icon>
          <span>表格设置</span>
        </el-button>
      </el-space>
    </div>
    <!--表格设置组件  -->
    <el-dialog v-model="dialogFormVisible" title="表格设置" :modal="false">
      <el-space wrap>
        <p class="text-sm">
          多选：
          <el-radio-group v-model="select" size="small">
            <el-radio-button value="yes">是</el-radio-button>
            <el-radio-button value="no">否</el-radio-button>
          </el-radio-group>
        </p>
        <!--todo 隐藏列支持表格内容动态   columns 根据columns动态生成     -->
        <!--        <p class="text-sm">动态列：</p>
                <el-radio-group v-model="hideVal" size="small">
                  <el-radio-button value="nohide">不隐藏</el-radio-button>
                  <el-radio-button value="hideDate">隐藏日期</el-radio-button>
                  <el-radio-button value="hideName">隐藏姓名</el-radio-button>
                  <el-radio-button value="hideAddress">隐藏地址</el-radio-button>
                </el-radio-group>-->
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
      <template #footer>
        <div class="dialog-footer">
          <!--          <el-button @click="dialogFormVisible = false">Cancel</el-button>-->
          <!--          <el-button type="primary" @click="dialogFormVisible = false">-->
          <!--            Confirm-->
          <!--          </el-button>-->
        </div>
      </template>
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
