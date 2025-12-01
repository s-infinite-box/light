import AES from "./form/aes.vue";
import PasswordManagement from "./password/index.vue";
import CategoryManagement from "./category/index.vue";
import TagManagement from "./tag/index.vue";

export const list = [
  {
    key: "AES",
    content: "提供AES加密解密相关功能",
    title: "AES",
    component: AES
  },
  {
    key: "PASSWORD",
    content: "密码管理功能，包括密码的增删改查",
    title: "密码管理",
    component: PasswordManagement
  },
  {
    key: "CATEGORY",
    content: "分类管理功能，管理密码分类信息",
    title: "分类管理",
    component: CategoryManagement
  },
  {
    key: "TAG",
    content: "标签管理功能，管理密码标签信息",
    title: "标签管理",
    component: TagManagement
  }
];
