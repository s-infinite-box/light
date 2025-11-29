import { onMounted, reactive, ref, type Ref, watchEffect } from "vue";
import type { Align, LoadingConfig, PaginationProps } from "@pureadmin/table";
import { getDictPage, deleteDict, queryPassword, type DictModel } from "@/api/password";
import { message } from "@/utils/message";
import { ElButton, ElIcon, ElMessageBox, ElTooltip, ElTag } from "element-plus";
import { Edit, Delete } from "@element-plus/icons-vue";

export function useColumns() {
  const dataList = ref<DictModel[]>([]);
  const loading = ref(true);
  const searchName = ref("");
  const select = ref("yes");
  const hideVal = ref("nohide");
  const tableSize: Ref<"" | "large" | "default" | "small"> = ref("default");
  const paginationAlign = ref("right");

  // 检查分类是否被使用
  const checkCategoryUsage = async (categoryId: string): Promise<number> => {
    try {
      const res = await queryPassword({ category: categoryId });
      return res.data?.length || 0;
    } catch (err) {
      // 错误已由统一错误处理器处理，重新抛出错误阻止删除操作
      throw err;
    }
  };

  // 删除分类
  const handleDelete = async (row: DictModel) => {
    try {
      // 检查是否被密码使用
      const usageCount = await checkCategoryUsage(row.id);
      
      let confirmMessage = `确定要删除分类 "${row.name}" 吗？`;
      let confirmType: "warning" | "error" = "warning";
      
      if (usageCount > 0) {
        confirmMessage = `分类 "${row.name}" 正在被 ${usageCount} 个密码使用，删除后这些密码将失去分类信息。确定要删除吗？`;
        confirmType = "error";
      }
      
      await ElMessageBox.confirm(
        confirmMessage,
        "删除确认",
        {
          confirmButtonText: "确定删除",
          cancelButtonText: "取消",
          type: confirmType,
          dangerouslyUseHTMLString: false
        }
      );
      
      await deleteDict(row.id);
      message("分类删除成功", { type: "success" });
      onChange(); // 刷新列表
    } catch (err) {
      // 用户取消删除操作，不显示错误
      if (err === "cancel") {
        return;
      }
      // 其他错误已由统一错误处理器处理
    }
  };

  // 编辑分类回调
  const onEdit = ref<(row: DictModel) => void>(() => {});
  const onDelete = ref<(row: DictModel) => void>(handleDelete);

  const columns: TableColumnList = [
    {
      type: "selection",
      align: "left",
      reserveSelection: true,
      hide: () => select.value === "no"
    },
    {
      label: "分类名称",
      prop: "name",
      minWidth: 120
    },
    {
      label: "颜色标识",
      prop: "value",
      minWidth: 100,
      cellRenderer: ({ row }) => {
        const color = row.value || "#409EFF";
        return (
          <div class="flex items-center gap-2">
            <div 
              class="w-4 h-4 rounded border"
              style={{ backgroundColor: color }}
            ></div>
            <ElTag color={color} style={{ color: getContrastColor(color) }}>
              {row.name}
            </ElTag>
          </div>
        );
      }
    },
    {
      label: "创建时间",
      prop: "created_date",
      minWidth: 160,
      formatter: (row) => {
        return new Date(row.created_date).toLocaleString();
      }
    },
    {
      label: "更新时间",
      prop: "updated_date",
      minWidth: 160,
      formatter: (row) => {
        return new Date(row.updated_date).toLocaleString();
      }
    },
    {
      label: "操作",
      fixed: "right",
      width: 120,
      cellRenderer: ({ row }) => (
        <div class="flex gap-2">
          <ElTooltip content="编辑">
            <ElButton
              size="small"
              type="primary"
              text
              onClick={() => onEdit.value(row)}
            >
              <ElIcon>
                <Edit />
              </ElIcon>
            </ElButton>
          </ElTooltip>
          <ElTooltip content="删除">
            <ElButton
              size="small"
              type="danger"
              text
              onClick={() => handleDelete(row)}
            >
              <ElIcon>
                <Delete />
              </ElIcon>
            </ElButton>
          </ElTooltip>
        </div>
      )
    }
  ];

  /** 分页配置 */
  const pagination = reactive<PaginationProps>({
    pageSize: 10,
    currentPage: 1,
    pageSizes: [5, 10, 15, 50, 100],
    total: 0,
    align: "right",
    background: true,
    size: "default"
  });

  /** 加载动画配置 */
  const loadingConfig = reactive<LoadingConfig>({
    text: "正在加载分类数据...",
    viewBox: "-10, -10, 50, 50",
    spinner: `
        <path class="path" d="
          M 30 15
          L 28 17
          M 25.61 25.61
          A 15 15, 0, 0, 1, 15 30
          A 15 15, 0, 1, 1, 27.99 7.5
          L 15 15
        " style="stroke-width: 4px; fill: rgba(0, 0, 0, 0)"/>
      `
  });

  // 获取对比色（用于标签文字颜色）
  function getContrastColor(hexColor: string): string {
    // 移除 # 号
    const color = hexColor.replace('#', '');
    
    // 转换为 RGB
    const r = parseInt(color.substr(0, 2), 16);
    const g = parseInt(color.substr(2, 2), 16);
    const b = parseInt(color.substr(4, 2), 16);
    
    // 计算亮度
    const brightness = (r * 299 + g * 587 + b * 114) / 1000;
    
    // 根据亮度返回黑色或白色
    return brightness > 128 ? '#000000' : '#ffffff';
  }

  async function onChange() {
    loading.value = true;
    try {
      const res = await getDictPage(
        pagination.currentPage,
        pagination.pageSize,
        "category", // 固定查询分类类型
        searchName.value
      );
      
      pagination.total = res.data.total_items;
      dataList.value = res.data.page_data;
      console.log("分类数据:", res);
    } catch (err) {
      // 错误已由统一错误处理器处理，这里只需要设置默认值
      dataList.value = [];
      pagination.total = 0;
    } finally {
      loading.value = false;
    }
  }

  function onSizeChange(val) {
    pagination.pageSize = val;
    onChange();
  }

  function onCurrentChange(val) {
    pagination.currentPage = val;
    onChange();
  }

  watchEffect(() => {
    pagination.align = paginationAlign.value as Align;
  });

  onMounted(() => {
    onChange();
  });

  return {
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
  };
}