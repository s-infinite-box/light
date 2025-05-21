import { http } from "@/utils/http";
import { api_base_uri } from "@/api/commonType";

export type PasswordModel = {
  // 用户名，用于标识用户的身份
  username: string;
  // 密码，用于验证用户的身份
  password: string;
  // 分类，表示用户或资源的类别
  category: string;
  // ID，唯一标识用户或资源的编号
  id: string;
  // 创建日期，记录用户或资源被创建的时间
  created_date: Date;
  // 创建者，记录创建用户或资源的人员
  created_by: string;
  // 更新日期，记录用户或资源最后一次被更新的时间
  updated_date: Date;
  // 更新者，记录最后一次更新用户或资源的人员
  updated_by: string;
  // 删除标志，用于软删除用户或资源，1表示已删除，0表示未删除
  is_delete: number;
};

export type getPasswordResult = {
  total: number;
  data: PasswordModel[];
};

export const getPassword = (
  page: number,
  per_page: number,
  searchArgs: { uname: string; category: string }
): Promise<getPasswordResult> => {
  return http.request<getPasswordResult>("get", api_base_uri + "/passwd", {
    params: {
      page,
      per_page,
      username: searchArgs.uname,
      category: searchArgs.category
    }
  });
};
