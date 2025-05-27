import { form } from "@/router/enums";

export default {
  path: "/encryption",
  redirect: "/encryption/index",
  name: "encryption-mgr",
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
        title: "加密"
      }
    },
    {
      path: "/password/index",
      name: "password-mgr",
      component: () => import("@/views/encryption/password/index.vue"),
      meta: {
        title: "密码管理"
      }
    }
  ]
} satisfies RouteConfigsTable;
