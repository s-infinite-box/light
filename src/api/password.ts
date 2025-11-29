import { http } from "@/utils/http";
import { api_base_uri } from "@/api/commonType";
import { withErrorHandling, withBatchErrorHandling, ErrorHandler } from "@/utils/errorHandler";

// 密码实体类型定义
export type PasswordModel = {
  id: string; // UUID
  username?: string; // 用户名，可选
  password: string; // 密码
  category: string; // 分类ID
  created_date: string; // 创建日期
  created_by: string; // 创建者
  updated_date: string; // 更新日期
  updated_by: string; // 更新者
  is_delete: number; // 删除标志，0未删除，1已删除
};

// 字典实体类型定义
export type DictModel = {
  id: string; // UUID
  name: string; // 名称
  type?: string; // 类型：'category' | 'tag'
  value?: string; // 值，存储颜色或其他配置信息
  created_date: string; // 创建日期
  created_by: string; // 创建者
  updated_date: string; // 更新日期
  updated_by: string; // 更新者
  is_delete: number; // 删除标志，0未删除，1已删除
};

// 通用响应类型
export type ApiResponse<T> = {
  code: number;
  data: T;
  message: string;
  state: string;
};

// 分页响应类型
export type PageResult<T> = {
  total_items: number;
  total_pages: number;
  page_data: T[];
};

// 密码创建请求类型
export type PasswordCreateRequest = {
  username?: string;
  password: string;
  category: string; // 分类ID
};

// 密码更新请求类型
export type PasswordUpdateRequest = {
  id: string;
  username?: string;
  password?: string;
  category?: string;
};

// 密码查询请求类型
export type PasswordQueryRequest = {
  page?: number;
  per_page?: number;
  username?: string;
  category?: string;
};

// 获取密码分页列表
export const getPassword = (
  current_page: number,
  page_count: number,
  username?: string,
  category?: string
): Promise<ApiResponse<PageResult<PasswordModel>>> => {
  return withErrorHandling(() =>
    http.request<ApiResponse<PageResult<PasswordModel>>>(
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
    )
  );
};

// 创建密码
export const createPassword = (
  data: PasswordCreateRequest
): Promise<ApiResponse<PasswordModel>> => {
  return withErrorHandling(() =>
    http.request<ApiResponse<PasswordModel>>(
      "post",
      api_base_uri + "/passwd/create",
      { data }
    )
  );
};

// 更新密码
export const updatePassword = (
  id: string,
  data: Partial<PasswordCreateRequest>
): Promise<ApiResponse<PasswordModel>> => {
  return withErrorHandling(() =>
    http.request<ApiResponse<PasswordModel>>(
      "patch",
      api_base_uri + `/passwd/update_by_id/${id}`,
      { data }
    )
  );
};

// 删除密码
export const deletePassword = (
  id: string
): Promise<ApiResponse<void>> => {
  return withErrorHandling(() =>
    http.request<ApiResponse<void>>(
      "delete",
      api_base_uri + `/passwd/delete_by_id/${id}`
    )
  );
};

// 查询密码列表
export const queryPassword = (
  params?: PasswordQueryRequest
): Promise<ApiResponse<PasswordModel[]>> => {
  return withErrorHandling(() =>
    http.request<ApiResponse<PasswordModel[]>>(
      "get",
      api_base_uri + "/passwd/query",
      { params }
    )
  );
};

// 字典创建请求类型
export type DictCreateRequest = {
  name: string;
  type?: string; // 'category' | 'tag'
  value?: string; // 存储颜色或其他配置信息
};

// 字典更新请求类型
export type DictUpdateRequest = {
  id: string;
  name?: string;
  type?: string;
  value?: string;
};

// 字典查询请求类型
export type DictQueryRequest = {
  page?: number;
  per_page?: number;
  type?: string; // 'category' | 'tag'
  name?: string; // 搜索关键词
};

// 获取字典数据（分类和标签）
export const getDict = (
  type?: string,
  name?: string
): Promise<ApiResponse<DictModel[]>> => {
  return withErrorHandling(() =>
    http.request<ApiResponse<DictModel[]>>(
      "get", 
      api_base_uri + "/dict/query",
      {
        params: { type, name }
      }
    )
  );
};

// 获取字典分页列表
export const getDictPage = (
  current_page: number,
  page_count: number,
  type?: string,
  name?: string
): Promise<ApiResponse<PageResult<DictModel>>> => {
  return withErrorHandling(() =>
    http.request<ApiResponse<PageResult<DictModel>>>(
      "get",
      api_base_uri + "/dict/page",
      {
        params: {
          page: current_page,
          per_page: page_count,
          type,
          name
        }
      }
    )
  );
};

// 创建字典
export const createDict = (
  data: DictCreateRequest
): Promise<ApiResponse<DictModel>> => {
  return withErrorHandling(() =>
    http.request<ApiResponse<DictModel>>(
      "post",
      api_base_uri + "/dict/create",
      { data }
    )
  );
};

// 更新字典
export const updateDict = (
  id: string,
  data: Partial<DictCreateRequest>
): Promise<ApiResponse<DictModel>> => {
  return withErrorHandling(() =>
    http.request<ApiResponse<DictModel>>(
      "patch",
      api_base_uri + `/dict/update_by_id/${id}`,
      { data }
    )
  );
};

// 删除字典
export const deleteDict = (
  id: string
): Promise<ApiResponse<void>> => {
  return withErrorHandling(() =>
    http.request<ApiResponse<void>>(
      "delete",
      api_base_uri + `/dict/delete_by_id/${id}`
    )
  );
};

// 密码标签关联实体类型定义
export type PasswordTagModel = {
  id: string; // UUID
  passwd_id: string; // 密码ID
  tag_id: string; // 标签ID
  created_date: string; // 创建日期
  created_by: string; // 创建者
  updated_date: string; // 更新日期
  updated_by: string; // 更新者
  is_delete: number; // 删除标志，0未删除，1已删除
};

// 密码标签关联创建请求类型
export type PasswordTagCreateRequest = {
  passwd_id: string;
  tag_id: string;
};

// 查询密码标签关联
export const queryPasswordTag = (
  params?: { passwd_id?: string; tag_id?: string }
): Promise<ApiResponse<PasswordTagModel[]>> => {
  return withErrorHandling(() =>
    http.request<ApiResponse<PasswordTagModel[]>>(
      "get",
      api_base_uri + "/passwd_tag/query",
      { params }
    )
  );
};

// 创建密码标签关联
export const createPasswordTag = (
  data: PasswordTagCreateRequest
): Promise<ApiResponse<PasswordTagModel>> => {
  return withErrorHandling(() =>
    http.request<ApiResponse<PasswordTagModel>>(
      "post",
      api_base_uri + "/passwd_tag/create",
      { data }
    )
  );
};

// 删除密码标签关联
export const deletePasswordTag = (
  id: string
): Promise<ApiResponse<void>> => {
  return withErrorHandling(() =>
    http.request<ApiResponse<void>>(
      "delete",
      api_base_uri + `/passwd_tag/delete_by_id/${id}`
    )
  );
};

// 批量删除密码的所有标签关联
export const deletePasswordTagsByPasswordId = async (
  passwordId: string
): Promise<void> => {
  return withErrorHandling(async () => {
    // 先查询该密码的所有标签关联
    const res = await queryPasswordTag({ passwd_id: passwordId });
    const passwordTags = res.data || [];
    
    // 使用批量错误处理进行删除
    const results = await withBatchErrorHandling(
      passwordTags.map(tag => () => deletePasswordTag(tag.id)),
      false // 不显示单个错误，统一处理
    );
    
    // 检查是否有失败的操作
    const failures = results.filter(result => !result.success);
    if (failures.length > 0) {
      throw ErrorHandler.createBusinessError(
        `删除密码标签关联失败，${failures.length}/${passwordTags.length} 个操作失败`
      );
    }
  });
};

// 批量创建密码标签关联
export const createPasswordTags = async (
  passwordId: string,
  tagIds: string[]
): Promise<void> => {
  return withErrorHandling(async () => {
    // 使用批量错误处理进行创建
    const results = await withBatchErrorHandling(
      tagIds.map(tagId => () => 
        createPasswordTag({
          passwd_id: passwordId,
          tag_id: tagId
        })
      ),
      false // 不显示单个错误，统一处理
    );
    
    // 检查是否有失败的操作
    const failures = results.filter(result => !result.success);
    if (failures.length > 0) {
      throw ErrorHandler.createBusinessError(
        `创建密码标签关联失败，${failures.length}/${tagIds.length} 个操作失败`
      );
    }
  });
};

// 更新密码的标签关联（先删除旧的，再创建新的）
export const updatePasswordTags = async (
  passwordId: string,
  tagIds: string[]
): Promise<void> => {
  return withErrorHandling(async () => {
    // 先删除现有的所有关联
    await deletePasswordTagsByPasswordId(passwordId);
    
    // 如果有新标签，则创建新关联
    if (tagIds.length > 0) {
      await createPasswordTags(passwordId, tagIds);
    }
  });
};

// 获取密码的关联标签
export const getPasswordTags = async (
  passwordId: string
): Promise<DictModel[]> => {
  return withErrorHandling(async () => {
    // 查询密码标签关联
    const tagRelations = await queryPasswordTag({ passwd_id: passwordId });
    const tagIds = tagRelations.data?.map(rel => rel.tag_id) || [];
    
    if (tagIds.length === 0) {
      return [];
    }
    
    // 查询标签详情
    const tagsRes = await getDict("tag");
    const allTags = tagsRes.data || [];
    
    // 过滤出该密码关联的标签
    return allTags.filter(tag => tagIds.includes(tag.id));
  }, false); // 不显示错误消息，返回空数组作为默认值
};
