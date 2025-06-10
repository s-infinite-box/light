<script setup lang="ts">
import { useColumns } from "./columns";
import { ref } from "vue";
import { addDialog } from "@/components/ReDialog";
import create from "./create.vue";
import { message } from "@/utils/message";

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
  onCurrentChange
} = useColumns();

const dialogFormVisible = ref(false);

// 结合Form表单（第一种方式，弹框关闭立刻恢复初始值）通过 props 属性接收子组件的 prop 并赋值
function createPasswd() {
  addDialog({
    width: "35%",
    // size: "30%",
    title: "结合Form表单（第一种方式）",
    //  内容指向子组件
    contentRenderer: () => create,
    props: {
      // 赋默认值
      formInline: {
        user: "pp",
        region: "浙江"
      }
    },
    closeCallBack: ({ options, args }) => {
      // options.props 是响应式的
      const text = `姓名：${options.props.formInline.user} 城市：${options.props.formInline.region}`;
      if (args?.command === "cancel") {
        // 您点击了取消按钮
        message(`您点击了取消按钮，当前表单数据为 ${text}`);
      } else if (args?.command === "sure") {
        message(`您点击了确定按钮，当前表单数据为 ${text}`);
      } else {
        message(
          `您点击了右上角关闭按钮或空白页或按下了esc键，当前表单数据为 ${text}`
        );
      }
    }
  });
}
</script>

<template>
  <div>
    <!-- 条件查询 -->
    <el-space wrap>
      用户名
      <el-input
        v-model="username"
        clearable
        class="inline-input w-50"
        placeholder="请输入账号"
        @change="onChange"
      />
      分类
      <el-select
        v-model="category"
        multiple
        filterable
        remote
        reserve-keyword
        placeholder="Please enter a keyword"
        :remote-method="
          () => {
            console.log('remote');
          }
        "
        :loading="loading"
        style="width: 240px"
      >
        <el-option
          v-for="item in [
            ref('init_test_category'),
            ref('init_test_category1'),
            ref('init_test_category2')
          ]"
          :key="item.value"
          :value="item.value"
        />
      </el-select>
      <el-button @click="onChange">
        <el-icon>
          <Search />
        </el-icon>
      </el-button>
    </el-space>
    <!--弹窗 新增密码、表格设置 -->
    <el-space class="float-right" wrap>
      <el-button @click="createPasswd">
        <el-icon>
          <Plus />
        </el-icon>
      </el-button>
      <el-button plain @click="dialogFormVisible = true">
        <el-icon>
          <Setting />
        </el-icon>
      </el-button>
    </el-space>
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
</template>
