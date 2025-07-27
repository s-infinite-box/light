import { onMounted, reactive, ref, type Ref, watchEffect } from "vue";
import type { Align, LoadingConfig, PaginationProps } from "@pureadmin/table";
import { getPassword } from "@/api/password";
import { message } from "@/utils/message";

export function buildCategory() {
  const categoryList = ref([]);

  function onChange() {}

  return {
    categoryList,
    onChange
  };
}

export function useColumns() {
  const dataList = ref([]);
  const loading = ref(true);
  const username = ref("");
  const select = ref("yes");
  const category: Ref<string[]> = ref([]);
  const hideVal = ref("nohide");
  const tableSize: Ref<"" | "large" | "default" | "small"> = ref("default");
  const paginationAlign = ref("right");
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
      hide: () => hideVal.value === "hideDate"
    },
    {
      label: "密码",
      prop: "password",
      hide: () => hideVal.value === "hideName"
    },
    {
      label: "分类",
      prop: "category",
      hide: () => hideVal.value === "hideAddress"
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

  function onChange() {
    loading.value = true;
    getPassword(
      pagination.currentPage,
      pagination.pageSize,
      username.value,
      category.value
    )
      .then(res => {
        pagination.total = res.data.total_items;
        dataList.value = res.data.page_data;
        console.log(res);
        console.log(dataList.value);
      })
      .catch(err => {
        message("查询失败，稍后再试", { type: "error" });
        console.error(err);
      });
    loading.value = false;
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
    onCurrentChange
  };
}
