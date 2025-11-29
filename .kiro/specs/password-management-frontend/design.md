# 密码管理系统前端设计文档

## 概述

基于Vue 3 + TypeScript + Element Plus技术栈，设计一个现代化的密码管理系统前端，采用组合式API和响应式设计，确保代码简洁、可维护性强。

## 架构设计

### 整体架构

基于现有的 `src/views/encryption` 结构，扩展密码管理功能：

```
src/views/encryption/
├── password/                     # 密码管理模块（已存在，需完善）
│   ├── index.vue                # 主页面
│   ├── create.vue               # 创建/编辑表单
│   └── columns.tsx              # 表格列定义和逻辑
├── category/                    # 分类管理模块（新增）
│   ├── index.vue                # 分类管理页面
│   ├── form.vue                 # 分类表单
│   └── columns.tsx              # 分类表格逻辑
└── tag/                         # 标签管理模块（新增）
    ├── index.vue                # 标签管理页面
    ├── form.vue                 # 标签表单
    └── columns.tsx              # 标签表格逻辑
```

### 核心设计原则

1. **单一职责** - 每个组件只负责一个功能
2. **组合优于继承** - 使用组合式API和组合式函数
3. **类型安全** - 全面使用TypeScript类型定义
4. **响应式设计** - 支持桌面和移动端
5. **无障碍访问** - 遵循WCAG 2.1标准

## 组件设计

### 1. 复用现有组件

基于现有的 `@pureadmin/table` 和 `ReDialog` 组件，无需创建新的通用组件：

- **表格组件** - 使用现有的 `pure-table` 组件
- **对话框组件** - 使用现有的 `addDialog` 函数和 `ReDialog` 组件
- **表单组件** - 使用 Element Plus 的原生表单组件

### 2. 业务组件

#### PasswordCard 组件
```typescript
// components/password/PasswordCard.vue
interface PasswordItem {
  id: string // UUID
  username?: string
  password: string
  category: string // 分类ID
  created_date: string
  created_by: string
  updated_date: string
  updated_by: string
  is_delete: number
}
```

**功能特性：**
- 密码隐藏/显示切换
- 一键复制功能
- 快速编辑入口
- 标签颜色显示

#### CategorySelector 组件
```typescript
// components/category/CategorySelector.vue
interface CategoryItem {
  id: string // UUID
  name: string
  type?: string // 'category'
  value?: string // 存储颜色或其他配置信息
  created_date: string
  created_by: string
  updated_date: string
  updated_by: string
  is_delete: number
}
```

**功能特性：**
- 下拉选择器
- 支持搜索过滤
- 快速新建分类
- 分类图标显示

#### TagSelector 组件
```typescript
// components/tag/TagSelector.vue
interface TagItem {
  id: string // UUID
  name: string
  type?: string // 'tag'
  value?: string // 存储颜色或其他配置信息
  created_date: string
  created_by: string
  updated_date: string
  updated_by: string
  is_delete: number
}
```

**功能特性：**
- 多选标签
- 颜色标识
- 快速新建标签
- 标签建议

## 数据模型设计

### API接口类型定义

```typescript
// types/api.ts

// 通用响应类型
interface ApiResponse<T> {
  code: number
  message: string
  data: T
}

// 分页响应类型
interface PageResponse<T> {
  list: T[]
  total: number
  page: number
  pageSize: number
}

// 密码相关类型
interface PasswordCreateRequest {
  username?: string
  password: string
  category: string // 分类ID
}

interface PasswordUpdateRequest extends Partial<PasswordCreateRequest> {
  id: string // UUID
}

interface PasswordQueryRequest {
  username?: string
  category?: string
  page?: number
  pageSize?: number
}

// 字典相关类型
interface DictCreateRequest {
  name: string
  type?: string // 'category' | 'tag'
  value?: string // 存储颜色或其他配置信息
}

interface DictUpdateRequest extends Partial<DictCreateRequest> {
  id: string // UUID
}

interface DictQueryRequest {
  type?: string // 'category' | 'tag'
  name?: string // 搜索关键词
  page?: number
  pageSize?: number
}

// 密码标签关联类型
interface PasswordTagCreateRequest {
  passwd_id: string
  tag_id: string
}

interface PasswordTagItem {
  id: string // UUID
  passwd_id: string
  tag_id: string
  created_date: string
  created_by: string
  updated_date: string
  updated_by: string
  is_delete: number
}
```

### 组合式函数设计

基于现有的 `columns.tsx` 模式，使用组合式函数管理状态和逻辑：

```typescript
// views/encryption/password/columns.tsx (扩展现有文件)
export function usePasswordColumns() {
  const dataList = ref<PasswordItem[]>([])
  const loading = ref(true)
  const username = ref("")
  const category = ref("")
  
  // 复用现有的分页配置
  const pagination = reactive<PaginationProps>({
    pageSize: 10,
    currentPage: 1,
    pageSizes: [5, 10, 15, 50, 100],
    total: 0,
    align: "right",
    background: true,
    size: "default"
  })

  // 获取密码列表
  const fetchPasswords = async () => {
    loading.value = true
    try {
      const response = await getPassword(
        pagination.currentPage,
        pagination.pageSize,
        username.value,
        category.value
      )
      pagination.total = response.data.total_items
      dataList.value = response.data.page_data
    } catch (err) {
      message("查询失败，稍后再试", { type: "error" })
    } finally {
      loading.value = false
    }
  }

  return {
    dataList,
    loading,
    username,
    category,
    pagination,
    fetchPasswords
  }
}
```

## API接口设计

### 统一的API客户端

```typescript
// api/client.ts
class ApiClient {
  private baseURL = '/api'

  async request<T>(
    method: string,
    url: string,
    data?: any
  ): Promise<ApiResponse<T>> {
    const response = await fetch(`${this.baseURL}${url}`, {
      method,
      headers: {
        'Content-Type': 'application/json',
      },
      body: data ? JSON.stringify(data) : undefined,
    })

    if (!response.ok) {
      throw new Error(`HTTP ${response.status}: ${response.statusText}`)
    }

    return response.json()
  }

  // CRUD操作的通用方法
  async create<T>(endpoint: string, data: any): Promise<ApiResponse<T>> {
    return this.request('POST', `${endpoint}/create`, data)
  }

  async getPage<T>(endpoint: string, params?: any): Promise<ApiResponse<PageResponse<T>>> {
    const query = params ? `?${new URLSearchParams(params)}` : ''
    return this.request('GET', `${endpoint}/page${query}`)
  }

  async query<T>(endpoint: string, params?: any): Promise<ApiResponse<T[]>> {
    const query = params ? `?${new URLSearchParams(params)}` : ''
    return this.request('GET', `${endpoint}/query${query}`)
  }

  async updateById<T>(endpoint: string, id: string, data: any): Promise<ApiResponse<T>> {
    return this.request('PATCH', `${endpoint}/update_by_id/${id}`, data)
  }

  async deleteById<T>(endpoint: string, id: string): Promise<ApiResponse<T>> {
    return this.request('DELETE', `${endpoint}/delete_by_id/${id}`)
  }
}

export const apiClient = new ApiClient()
```

### 具体API实现

```typescript
// api/password.ts
export const passwordApi = {
  create: (data: PasswordCreateRequest) => 
    apiClient.create<PasswordItem>('/passwd', data),
  
  getPage: (params?: PasswordQueryRequest) => 
    apiClient.getPage<PasswordItem>('/passwd', params),
  
  query: (params?: PasswordQueryRequest) => 
    apiClient.query<PasswordItem>('/passwd', params),
  
  updateById: (id: string, data: PasswordUpdateRequest) => 
    apiClient.updateById<PasswordItem>('/passwd', id, data),
  
  deleteById: (id: string) => 
    apiClient.deleteById<void>('/passwd', id),
}

// api/dict.ts
export const dictApi = {
  create: (data: DictCreateRequest) => 
    apiClient.create<CategoryItem | TagItem>('/dict', data),
  
  getPage: (params?: DictQueryRequest) => 
    apiClient.getPage<CategoryItem | TagItem>('/dict', params),
  
  query: (params?: DictQueryRequest) => 
    apiClient.query<CategoryItem | TagItem>('/dict', params),
  
  updateById: (id: string, data: DictUpdateRequest) => 
    apiClient.updateById<CategoryItem | TagItem>('/dict', id, data),
  
  deleteById: (id: string) => 
    apiClient.deleteById<void>('/dict', id),
}

// api/passwordTag.ts
export const passwordTagApi = {
  create: (data: PasswordTagCreateRequest) => 
    apiClient.create<PasswordTagItem>('/passwd_tag', data),
  
  query: (params?: { passwd_id?: string; tag_id?: string }) => 
    apiClient.query<PasswordTagItem>('/passwd_tag', params),
  
  deleteById: (id: string) => 
    apiClient.deleteById<void>('/passwd_tag', id),
}
```

## 用户界面设计

### 页面布局

#### 密码管理页面
```
┌─────────────────────────────────────────────────────────┐
│ 密码管理                                    [+ 新增密码] │
├─────────────────────────────────────────────────────────┤
│ [搜索框] [分类筛选] [标签筛选] [排序] [视图切换]          │
├─────────────────────────────────────────────────────────┤
│ ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌─────────┐        │
│ │ 网站A   │ │ 网站B   │ │ 网站C   │ │ 网站D   │        │
│ │ user123 │ │ admin   │ │ john    │ │ test    │        │
│ │ ******* │ │ ******* │ │ ******* │ │ ******* │        │
│ │ [复制]  │ │ [复制]  │ │ [复制]  │ │ [复制]  │        │
│ └─────────┘ └─────────┘ └─────────┘ └─────────┘        │
├─────────────────────────────────────────────────────────┤
│                    [上一页] 1 2 3 [下一页]              │
└─────────────────────────────────────────────────────────┘
```

#### 分类/标签管理页面
```
┌─────────────────────────────────────────────────────────┐
│ 分类管理                                    [+ 新增分类] │
├─────────────────────────────────────────────────────────┤
│ [搜索框] [排序]                                         │
├─────────────────────────────────────────────────────────┤
│ │ 名称     │ 颜色   │ 描述       │ 使用次数 │ 操作     │ │
│ │ 工作     │ 🔵     │ 工作相关   │ 15      │ 编辑删除 │ │
│ │ 个人     │ 🟢     │ 个人账户   │ 8       │ 编辑删除 │ │
│ │ 社交     │ 🟡     │ 社交媒体   │ 12      │ 编辑删除 │ │
├─────────────────────────────────────────────────────────┤
│                    [上一页] 1 2 3 [下一页]              │
└─────────────────────────────────────────────────────────┘
```

### 响应式设计

#### 桌面端 (>= 1024px)
- 三列布局：侧边栏 + 主内容 + 详情面板
- 卡片网格显示密码项
- 悬浮工具栏

#### 平板端 (768px - 1023px)
- 两列布局：主内容 + 可折叠侧边栏
- 列表显示密码项
- 底部工具栏

#### 移动端 (< 768px)
- 单列布局：全屏主内容
- 列表显示密码项
- 浮动操作按钮

## 错误处理策略

### 统一错误处理

```typescript
// utils/errorHandler.ts
export class ErrorHandler {
  static handle(error: any) {
    console.error('API Error:', error)
    
    if (error.response) {
      // HTTP错误
      const status = error.response.status
      const message = error.response.data?.message || '请求失败'
      
      switch (status) {
        case 400:
          ElMessage.error('请求参数错误')
          break
        case 401:
          ElMessage.error('未授权访问')
          // 跳转到登录页
          break
        case 403:
          ElMessage.error('权限不足')
          break
        case 404:
          ElMessage.error('资源不存在')
          break
        case 500:
          ElMessage.error('服务器内部错误')
          break
        default:
          ElMessage.error(message)
      }
    } else if (error.request) {
      // 网络错误
      ElMessage.error('网络连接失败，请检查网络设置')
    } else {
      // 其他错误
      ElMessage.error('操作失败，请稍后重试')
    }
  }
}
```

## 测试策略

### 基础测试
- 使用现有的开发环境进行功能测试
- 确保基本的CRUD操作正常工作
- 验证表单验证和错误处理

## 安全考虑

### 前端安全措施
1. **输入验证** - 所有用户输入进行客户端验证
2. **XSS防护** - 使用Vue的内置XSS防护
3. **敏感数据处理** - 密码字段特殊处理，不在控制台输出
4. **会话管理** - 自动登出和会话超时
5. **HTTPS强制** - 生产环境强制使用HTTPS

### 密码安全特性
1. **密码强度检测** - 实时密码强度评估
2. **安全复制** - 复制后自动清空剪贴板
3. **查看权限** - 密码查看需要二次确认
4. **操作日志** - 记录敏感操作日志