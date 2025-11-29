import { onMounted, reactive, ref, type Ref, watchEffect } from "vue";
import type { Align, LoadingConfig, PaginationProps } from "@pureadmin/table";
import { 
  getPassword, 
  deletePassword, 
  getDict, 
  getPasswordTags,
  type PasswordModel, 
  type DictModel 
} from "@/api/password";
import { message } from "@/utils/message";
import { ElButton, ElIcon, ElMessageBox, ElTooltip, ElTag } from "element-plus";
import { View, Hide, CopyDocument, Edit, Delete } from "@element-plus/icons-vue";

export function useColumns() {
  const dataList = ref<PasswordModel[]>([]);
  const loading = ref(true);
  const username = ref("");
  const select = ref("yes");
  const category = ref("");
  const hideVal = ref("nohide");
  const tableSize: Ref<"" | "large" | "default" | "small"> = ref("default");
  const paginationAlign = ref("right");
  const categoryMap = ref<Map<string, string>>(new Map());
  const passwordTagsMap = ref<Map<string, DictModel[]>>(new Map()); // 存储密码ID到标签的映射

  // 加载分类映射
  const loadCategoryMap = async () => {
    try {
      const res = await getDict("category");
      const map = new Map();
      res.data?.forEach((item: DictModel) => {
        map.set(item.id, item.name);
      });
      categoryMap.value = map;
    } catch (err) {
      // 错误已由统一错误处理器处理，这里只需要设置默认值
      categoryMap.value = new Map();
    }
  };

  // 加载密码标签映射
  const loadPasswordTags = async (passwords: PasswordModel[]) => {
    try {
      const tagsMap = new Map<string, DictModel[]>();
      
      // 并行获取所有密码的标签
      await Promise.all(
        passwords.map(async (password) => {
          const tags = await getPasswordTags(password.id);
          tagsMap.set(password.id, tags);
        })
      );
      
      passwordTagsMap.value = tagsMap;
    } catch (err) {
      // 错误已由统一错误处理器处理，这里只需要设置默认值
      passwordTagsMap.value = new Map();
    }
  };

  // 获取对比色（用于标签文字颜色）
  const getContrastColor = (hexColor: string): string => {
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
  };

  // 复制密码到剪贴板
  const copyPassword = async (password: string) => {
    try {
      await navigator.clipboard.writeText(password);
      message("密码已复制到剪贴板", { type: "success" });
    } catch (err) {
      // 降级方案
      const textArea = document.createElement("textarea");
      textArea.value = password;
      document.body.appendChild(textArea);
      textArea.select();
      document.execCommand("copy");
      document.body.removeChild(textArea);
      message("密码已复制到剪贴板", { type: "success" });
    }
  };

  // 删除密码
  const handleDelete = async (row: PasswordModel) => {
    try {
      await ElMessageBox.confirm(
        `确定要删除用户名为 "${row.username}" 的密码吗？`,
        "删除确认",
        {
          confirmButtonText: "确定",
          cancelButtonText: "取消",
          type: "warning"
        }
      );
      
      await deletePassword(row.id);
      message("删除成功", { type: "success" });
      onChange(); // 刷新列表
    } catch (err) {
      // 用户取消删除操作，不显示错误
      if (err === "cancel") {
        return;
      }
      // 其他错误已由统一错误处理器处理
    }
  };

  // 编辑密码回调
  const onEdit = ref<(row: PasswordModel) => void>(() => {});
  const onDelete = ref<(row: PasswordModel) => void>(handleDelete);

  const columns: TableColumnList = [
    {
      type: "selection",
      align: "left",
      reserveSelection: true,
      hide: () => select.value === "no"
    },
    {
      label: "用户名",
      prop: "username",
      minWidth: 120,
      hide: () => hideVal.value === "hideDate"
    },
    {
      label: "密码",
      prop: "password",
      minWidth: 150,
      hide: () => hideVal.value === "hideName",
      cellRenderer: ({ row }) => {
        const showPassword = ref(false);
        
        return (
          <div class="flex items-center gap-2">
            <span class="flex-1">
              {showPassword.value ? row.password : "••••••••"}
            </span>
            <ElTooltip content={showPassword.value ? "隐藏密码" : "显示密码"}>
              <ElButton
                size="small"
                text
                onClick={() => showPassword.value = !showPassword.value}
              >
                <ElIcon>
                  {showPassword.value ? <Hide /> : <View />}
                </ElIcon>
              </ElButton>
            </ElTooltip>
            <ElTooltip content="复制密码">
              <ElButton
                size="small"
                text
                onClick={() => copyPassword(row.password)}
              >
                <ElIcon>
                  <CopyDocument />
                </ElIcon>
              </ElButton>
            </ElTooltip>
          </div>
        );
      }
    },
    {
      label: "分类",
      prop: "category",
      minWidth: 100,
      hide: () => hideVal.value === "hideAddress",
      cellRenderer: ({ row }) => {
        return categoryMap.value.get(row.category) || row.category;
      }
    },
    {
      label: "标签",
      prop: "tags",
      minWidth: 200,
      cellRenderer: ({ row }) => {
        const tags = passwordTagsMap.value.get(row.id) || [];
        
        if (tags.length === 0) {
          return <span class="text-gray-400 text-sm">无标签</span>;
        }
        
        return (
          <div class="flex flex-wrap gap-1">
            {tags.map((tag) => (
              <ElTag
                key={tag.id}
                color={tag.value || "#409EFF"}
                style={{
                  color: getContrastColor(tag.value || "#409EFF"),
                  border: `1px solid ${tag.value || "#409EFF"}`
                }}
                size="small"
                round
              >
                {tag.name}
              </ElTag>
            ))}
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
    text: "正在加载第一页...",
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
    // svg: "",
    // background: rgba()
  });

  async function onChange() {
    loading.value = true;
    try {
      const res = await getPassword(
        pagination.currentPage,
        pagination.pageSize,
        username.value,
        category.value
      );
      
      pagination.total = res.data.total_items;
      dataList.value = res.data.page_data;
      
      // 加载密码的标签信息
      await loadPasswordTags(res.data.page_data);
      
      console.log("密码数据:", res);
      console.log("密码列表:", dataList.value);
    } catch (err) {
      // 错误已由统一错误处理器处理，这里只需要设置默认值
      dataList.value = [];
      pagination.total = 0;
    } finally {
      loading.value = false;
    }
  }

  function onSizeChange(val) {
    pagination.size = val;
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
    loadCategoryMap();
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
    username,
    category,
    onChange,
    onSizeChange,
    onCurrentChange,
    onEdit,
    onDelete
  };
}
