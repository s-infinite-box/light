# 统一错误处理系统

## 概述

本系统实现了一套完整的前端错误处理机制，提供统一的错误处理、友好的用户提示和详细的错误日志记录。

## 核心功能

### 1. 错误类型分类
- **网络错误** (NETWORK_ERROR): 网络连接失败
- **HTTP错误** (HTTP_ERROR): HTTP状态码错误 (4xx, 5xx)
- **业务错误** (BUSINESS_ERROR): 后端返回的业务逻辑错误
- **验证错误** (VALIDATION_ERROR): 数据验证失败
- **未知错误** (UNKNOWN_ERROR): 其他未分类错误

### 2. 自动错误处理
所有API函数已集成统一错误处理，包括：
- 自动显示友好的错误消息
- 详细的错误日志记录
- 错误类型自动识别和分类

### 3. 批量操作支持
- 支持批量API调用的错误处理
- 部分失败时的详细结果报告
- 灵活的错误显示控制

### 4. 重试机制
- 自动重试网络错误和服务器错误
- 可配置的重试次数和延迟
- 智能的重试条件判断

## 使用方式

### 基本API调用
```typescript
// API函数已经集成了错误处理，直接调用即可
try {
  const result = await getPassword(1, 10);
  // 处理成功结果
} catch (error) {
  // 错误已被统一处理，这里可以做额外处理
  // 比如设置默认值、更新UI状态等
}
```

### 手动错误处理包装
```typescript
import { withErrorHandling } from "@/utils/errorHandler";

const result = await withErrorHandling(async () => {
  // 你的API调用或其他可能出错的操作
  return await someApiCall();
});
```

### 批量操作
```typescript
import { withBatchErrorHandling } from "@/utils/errorHandler";

const operations = ids.map(id => () => deletePassword(id));
const results = await withBatchErrorHandling(operations);

// 处理结果
const failures = results.filter(r => !r.success);
console.log(`${failures.length} 个操作失败`);
```

### 重试机制
```typescript
import { withRetry } from "@/utils/errorHandler";

const result = await withRetry(
  () => getPassword(1, 10),
  3,    // 最大重试3次
  1000, // 每次重试间隔1秒
  true  // 显示错误消息
);
```

### 创建自定义错误
```typescript
import { ErrorHandler } from "@/utils/errorHandler";

// 创建业务错误
const businessError = ErrorHandler.createBusinessError("权限不足", 403);

// 创建验证错误
const validationError = ErrorHandler.createValidationError("密码长度不能少于6位");
```

## 错误消息映射

### HTTP状态码错误消息
- **400**: "请求参数错误，请检查输入信息"
- **401**: "登录已过期，请重新登录"
- **403**: "权限不足，无法执行此操作"
- **404**: "请求的资源不存在"
- **409**: "数据冲突，请刷新后重试"
- **422**: "数据验证失败，请检查输入信息"
- **429**: "请求过于频繁，请稍后再试"
- **500**: "服务器内部错误，请稍后重试"
- **502**: "网关错误，请稍后重试"
- **503**: "服务暂时不可用，请稍后重试"
- **504**: "请求超时，请稍后重试"

### 网络错误
- "网络连接失败，请检查网络设置"

## 日志记录

### 开发环境
- 在浏览器控制台输出详细的错误信息
- 包含错误类型、代码、消息和原始错误对象

### 生产环境
- 记录错误日志到本地存储
- 可扩展集成第三方日志服务（如Sentry）

## 已集成的组件

### API层面
- `src/api/password.ts` - 所有密码相关API
- 包括密码、分类、标签、密码标签关联的所有CRUD操作

### 组件层面
- `src/views/encryption/password/columns.tsx` - 密码管理页面
- `src/views/encryption/category/columns.tsx` - 分类管理页面
- `src/views/encryption/tag/columns.tsx` - 标签管理页面
- `src/views/encryption/password/create.vue` - 密码创建表单
- `src/components/TagSelector/index.vue` - 标签选择器组件

## 最佳实践

### 1. API调用
```typescript
// ✅ 推荐：直接调用API，错误会自动处理
try {
  const data = await getPassword(1, 10);
  this.dataList = data.data.page_data;
} catch (error) {
  // 设置默认值
  this.dataList = [];
}

// ❌ 不推荐：手动处理每个错误
try {
  const data = await getPassword(1, 10);
  this.dataList = data.data.page_data;
} catch (error) {
  console.error(error);
  message("获取数据失败", { type: "error" });
}
```

### 2. 用户操作确认
```typescript
// ✅ 推荐：只处理用户取消操作
try {
  await ElMessageBox.confirm("确定删除吗？");
  await deletePassword(id);
  message("删除成功", { type: "success" });
} catch (error) {
  if (error === "cancel") {
    return; // 用户取消，不显示错误
  }
  // 其他错误已由统一处理器处理
}
```

### 3. 静默错误处理
```typescript
// 对于不需要显示错误消息的场景
try {
  const tags = await getPasswordTags(passwordId);
  return tags;
} catch (error) {
  return []; // 返回默认值
}
```

## 扩展性

### 添加新的错误类型
在 `ErrorType` 枚举中添加新类型，并在 `parseError` 方法中添加相应的处理逻辑。

### 集成第三方日志服务
在 `logError` 方法中添加第三方服务的集成代码。

### 自定义错误消息
修改 `getHttpErrorMessage` 方法来自定义特定状态码的错误消息。

## 注意事项

1. **不要重复处理错误**: API函数已经集成了错误处理，组件中不需要再次显示错误消息
2. **合理使用静默模式**: 对于获取标签、分类等辅助数据，可以使用静默模式避免干扰用户
3. **保持一致性**: 所有新的API调用都应该使用统一的错误处理机制
4. **用户体验优先**: 错误消息应该对用户友好，避免技术术语

## 测试建议

1. **网络错误测试**: 断开网络连接测试网络错误处理
2. **HTTP错误测试**: 模拟各种HTTP状态码测试错误消息
3. **批量操作测试**: 测试部分成功、部分失败的场景
4. **重试机制测试**: 测试网络不稳定时的重试行为