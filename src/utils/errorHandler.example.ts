/**
 * 统一错误处理使用示例
 * 
 * 这个文件展示了如何在不同场景下使用统一错误处理机制
 */

import { 
  ErrorHandler, 
  withErrorHandling, 
  withBatchErrorHandling, 
  withRetry,
  ErrorType 
} from "./errorHandler";
import { getPassword, createPassword, deletePassword } from "@/api/password";

// 示例1: 基本API调用错误处理
export async function basicApiCallExample() {
  try {
    // API函数已经集成了错误处理，直接调用即可
    const result = await getPassword(1, 10);
    console.log("获取密码成功:", result);
    return result;
  } catch (error) {
    // 这里的error已经是ErrorInfo类型，包含了格式化的错误信息
    console.log("处理后的错误:", error);
    throw error;
  }
}

// 示例2: 手动使用withErrorHandling包装器
export async function manualErrorHandlingExample() {
  return withErrorHandling(async () => {
    // 模拟一个可能出错的操作
    const response = await fetch("/api/some-endpoint");
    if (!response.ok) {
      throw new Error(`HTTP ${response.status}: ${response.statusText}`);
    }
    return response.json();
  });
}

// 示例3: 批量操作错误处理
export async function batchOperationExample(passwordIds: string[]) {
  const deleteOperations = passwordIds.map(id => () => deletePassword(id));
  
  const results = await withBatchErrorHandling(deleteOperations, true);
  
  const successCount = results.filter(r => r.success).length;
  const failureCount = results.filter(r => !r.success).length;
  
  console.log(`批量删除完成: 成功 ${successCount} 个，失败 ${failureCount} 个`);
  
  return results;
}

// 示例4: 带重试机制的API调用
export async function retryExample() {
  return withRetry(
    () => getPassword(1, 10),
    3, // 最大重试3次
    1000, // 每次重试间隔1秒
    true // 显示错误消息
  );
}

// 示例5: 创建自定义业务错误
export function customErrorExample() {
  // 创建业务错误
  const businessError = ErrorHandler.createBusinessError("用户权限不足", 403);
  console.log("业务错误:", businessError);
  
  // 创建验证错误
  const validationError = ErrorHandler.createValidationError("密码长度不能少于6位");
  console.log("验证错误:", validationError);
}

// 示例6: 不显示错误消息的API调用
export async function silentApiCallExample() {
  return withErrorHandling(
    () => getPassword(1, 10),
    false // 不显示错误消息
  );
}

// 示例7: 在Vue组件中的使用方式
export const componentUsageExample = {
  // 在组件的方法中使用
  async loadData() {
    try {
      const passwords = await getPassword(1, 10);
      // 处理成功的数据
      return passwords;
    } catch (error) {
      // 错误已经被统一处理，这里可以做一些额外的处理
      // 比如设置默认值、更新UI状态等
      return { data: { page_data: [], total_items: 0 } };
    }
  },

  // 批量操作示例
  async batchDelete(ids: string[]) {
    const operations = ids.map(id => () => deletePassword(id));
    const results = await withBatchErrorHandling(operations);
    
    // 处理结果
    const failures = results.filter(r => !r.success);
    if (failures.length > 0) {
      console.warn(`${failures.length} 个删除操作失败`);
    }
    
    return results;
  }
};

// 示例8: 错误类型判断
export function handleSpecificErrors(error: any) {
  const errorInfo = ErrorHandler.handle(error, false); // 不显示消息，手动处理
  
  switch (errorInfo.type) {
    case ErrorType.NETWORK_ERROR:
      console.log("网络错误，请检查网络连接");
      break;
    case ErrorType.HTTP_ERROR:
      if (errorInfo.code === 401) {
        console.log("需要重新登录");
        // 跳转到登录页面
      } else if (errorInfo.code === 403) {
        console.log("权限不足");
      }
      break;
    case ErrorType.BUSINESS_ERROR:
      console.log("业务逻辑错误:", errorInfo.message);
      break;
    case ErrorType.VALIDATION_ERROR:
      console.log("数据验证失败:", errorInfo.message);
      break;
    default:
      console.log("未知错误:", errorInfo.message);
  }
}