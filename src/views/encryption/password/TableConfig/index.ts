import { withInstall } from "@pureadmin/utils";
import tableConfig from "./index.vue";
import { type Ref, ref } from "vue";
import type { PaginationProps } from "@pureadmin/table";

const TableConfig = withInstall(tableConfig);
// const select = ref("no");
// const hideVal = ref(false);
// const tableSize = ref(false);
// const pagination: Ref<PaginationProps> = ref();
// const paginationAlign = ref("center");
// const onChange1 = () => {};
export {
  TableConfig
  // select,
  // hideVal,
  // tableSize,
  // pagination,
  // paginationAlign,
  // onChange1
};
