import { $t } from "@/plugins/i18n";
import { form } from "@/router/enums";

export default {
  path: "/encryption",
  redirect: "/encryption/index",
  meta: {
    icon: "ri:edit-box-line",
    title: "密码管理",
    rank: form
  },
  children: [
    {
      path: "/encryption/index",
      name: "encryption",
      component: () => import("@/views/encryption/index.vue"),
      meta: {
        title: '密码管理'
      }
    }
  ]
} satisfies RouteConfigsTable;
