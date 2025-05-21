import { ref, onMounted, reactive, watchEffect, type Ref } from "vue";
import type { PaginationProps, LoadingConfig, Align } from "@pureadmin/table";
import { getPassword } from "@/api/password";

export function useColumns() {
  const dataList = ref([]);
  const loading = ref(true);
  const select = ref("no");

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

  const refreshData = () => {
    loading.value = true;
    getPassword(
      pagination.currentPage,
      pagination.pageSize,
      searchArgs
    ).then(res => {
      pagination.total = res.total;
      dataList.value = res.data;
    });
    loading.value = false;
  };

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

  const searchArgs = reactive({
    uname: "",
    category: ""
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
    refreshData();
  }

  function onSizeChange(val) {
    pagination.size = val;
    refreshData();
  }

  function onCurrentChange(val) {
    pagination.currentPage = val;
    refreshData();
  }

  watchEffect(() => {
    pagination.align = paginationAlign.value as Align;
  });

  onMounted(() => {
    refreshData();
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
    uname,
    category,
    onChange,
    onSizeChange,
    onCurrentChange
  };
}
