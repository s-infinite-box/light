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
export type getResult<T> = {
  code: number;
  data: T;
  message: string;
  state: string;
};
export type PageResult<T> = {
  total_items: number;
  total_pages: number;
  page_data: T[];
};

export const getPassword = (
  current_page: number,
  page_count: number,
  username: string,
  category: string[]
): Promise<getResult<PageResult<PasswordModel>>> => {
  return http.request<getResult<PageResult<PasswordModel>>>(
    "get",
    api_base_uri + "/passwd/page",
    {
      params: {
        page: current_page,
        per_page: page_count,
        username,
        category
      }
    }
  );
};

export type Dict = {
  // 用户名，用于标识用户的身份
  type: string;
  // 密码，用于验证用户的身份
  name: string;
  // 分类，表示用户或资源的类别
  value: string;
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

export const getDict = (type: string, name: string) => {
  return http.request<PageResult<Dict>>("get", api_base_uri + "/passwd", {
    params: {
      type,
      name
    }
  });
};
