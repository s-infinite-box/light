import { message } from "@/utils/message";
import type { PureHttpError } from "@/utils/http/types.d";

/**
 * 错误类型枚举
 */
export enum ErrorType {
  NETWORK_ERROR = "NETWORK_ERROR",
  HTTP_ERROR = "HTTP_ERROR", 
  BUSINESS_ERROR = "BUSINESS_ERROR",
  VALIDATION_ERROR = "VALIDATION_ERROR",
  UNKNOWN_ERROR = "UNKNOWN_ERROR"
}

/**
 * 错误信息接口
 */
export interface ErrorInfo {
  type: ErrorType;
  code?: number;
  message: string;
  originalError?: any;
}

/**
 * 统一错误处理类
 */
export class ErrorHandler {
  /**
   * 处理API错误
   * @param error 错误对象
   * @param showMessage 是否显示错误消息，默认true
   * @returns 格式化的错误信息
   */
  static handle(error: any, showMessage: boolean = true): ErrorInfo {
    const errorInfo = this.parseError(error);
    
    if (showMessage) {
      this.showErrorMessage(errorInfo);
    }
    
    // 记录错误日志
    this.logError(errorInfo);
    
    return errorInfo;
  }

  /**
   * 解析错误对象
   * @param error 原始错误
   * @returns 格式化的错误信息
   */
  private static parseError(error: any): ErrorInfo {
    // 取消请求的错误不处理
    if (error?.isCancelRequest) {
      return {
        type: ErrorType.UNKNOWN_ERROR,
        message: "请求已取消",
        originalError: error
      };
    }

    // HTTP响应错误
    if (error?.response) {
      const status = error.response.status;
      const data = error.response.data;
      
      return {
        type: ErrorType.HTTP_ERROR,
        code: status,
        message: this.getHttpErrorMessage(status, data),
        originalError: error
      };
    }
    
    // 网络错误
    if (error?.request) {
      return {
        type: ErrorType.NETWORK_ERROR,
        message: "网络连接失败，请检查网络设置",
        originalError: error
      };
    }
    
    // 业务逻辑错误（后端返回的错误）
    if (error?.code && error?.message) {
      return {
        type: ErrorType.BUSINESS_ERROR,
        code: error.code,
        message: error.message,
        originalError: error
      };
    }
    
    // 表单验证错误
    if (error?.name === "ValidationError") {
      return {
        type: ErrorType.VALIDATION_ERROR,
        message: error.message || "数据验证失败",
        originalError: error
      };
    }
    
    // 其他未知错误
    return {
      type: ErrorType.UNKNOWN_ERROR,
      message: error?.message || "操作失败，请稍后重试",
      originalError: error
    };
  }

  /**
   * 根据HTTP状态码获取错误消息
   * @param status HTTP状态码
   * @param data 响应数据
   * @returns 错误消息
   */
  private static getHttpErrorMessage(status: number, data?: any): string {
    // 优先使用后端返回的错误消息
    if (data?.message) {
      return data.message;
    }
    
    switch (status) {
      case 400:
        return "请求参数错误，请检查输入信息";
      case 401:
        return "登录已过期，请重新登录";
      case 403:
        return "权限不足，无法执行此操作";
      case 404:
        return "请求的资源不存在";
      case 409:
        return "数据冲突，请刷新后重试";
      case 422:
        return "数据验证失败，请检查输入信息";
      case 429:
        return "请求过于频繁，请稍后再试";
      case 500:
        return "服务器内部错误，请稍后重试";
      case 502:
        return "网关错误，请稍后重试";
      case 503:
        return "服务暂时不可用，请稍后重试";
      case 504:
        return "请求超时，请稍后重试";
      default:
        return `请求失败 (${status})，请稍后重试`;
    }
  }

  /**
   * 显示错误消息
   * @param errorInfo 错误信息
   */
  private static showErrorMessage(errorInfo: ErrorInfo): void {
    // 取消请求的错误不显示
    if (errorInfo.originalError?.isCancelRequest) {
      return;
    }

    message(errorInfo.message, {
      type: "error",
      duration: 3000,
      showClose: true
    });
  }

  /**
   * 记录错误日志
   * @param errorInfo 错误信息
   */
  private static logError(errorInfo: ErrorInfo): void {
    const logData = {
      timestamp: new Date().toISOString(),
      type: errorInfo.type,
      code: errorInfo.code,
      message: errorInfo.message,
      url: window.location.href,
      userAgent: navigator.userAgent,
      originalError: errorInfo.originalError
    };

    // 开发环境输出到控制台
    if (process.env.NODE_ENV === 'development') {
      console.group("🚨 API错误详情");
      console.error("错误类型:", errorInfo.type);
      console.error("错误代码:", errorInfo.code);
      console.error("错误消息:", errorInfo.message);
      console.error("原始错误:", errorInfo.originalError);
      console.groupEnd();
    }

    // 生产环境可以发送到日志服务
    // TODO: 集成日志服务，如Sentry等
  }

  /**
   * 创建业务错误
   * @param message 错误消息
   * @param code 错误代码
   * @returns 业务错误对象
   */
  static createBusinessError(message: string, code?: number): ErrorInfo {
    return {
      type: ErrorType.BUSINESS_ERROR,
      code,
      message
    };
  }

  /**
   * 创建验证错误
   * @param message 错误消息
   * @returns 验证错误对象
   */
  static createValidationError(message: string): ErrorInfo {
    return {
      type: ErrorType.VALIDATION_ERROR,
      message
    };
  }
}

/**
 * API调用包装器，自动处理错误
 * @param apiCall API调用函数
 * @param showError 是否显示错误消息，默认true
 * @returns Promise
 */
export async function withErrorHandling<T>(
  apiCall: () => Promise<T>,
  showError: boolean = true
): Promise<T> {
  try {
    return await apiCall();
  } catch (error) {
    const errorInfo = ErrorHandler.handle(error, showError);
    throw errorInfo;
  }
}

/**
 * 批量API调用包装器，处理部分失败的情况
 * @param apiCalls API调用函数数组
 * @param showError 是否显示错误消息，默认true
 * @returns Promise<Array<{success: boolean, data?: T, error?: ErrorInfo}>>
 */
export async function withBatchErrorHandling<T>(
  apiCalls: Array<() => Promise<T>>,
  showError: boolean = true
): Promise<Array<{success: boolean, data?: T, error?: ErrorInfo}>> {
  const results = await Promise.allSettled(
    apiCalls.map(call => withErrorHandling(call, false))
  );

  const processedResults = results.map(result => {
    if (result.status === "fulfilled") {
      return { success: true, data: result.value };
    } else {
      const errorInfo = result.reason as ErrorInfo;
      if (showError) {
        ErrorHandler.handle(errorInfo.originalError, true);
      }
      return { success: false, error: errorInfo };
    }
  });

  return processedResults;
}

/**
 * 重试机制包装器
 * @param apiCall API调用函数
 * @param maxRetries 最大重试次数，默认3次
 * @param retryDelay 重试延迟（毫秒），默认1000ms
 * @param showError 是否显示错误消息，默认true
 * @returns Promise
 */
export async function withRetry<T>(
  apiCall: () => Promise<T>,
  maxRetries: number = 3,
  retryDelay: number = 1000,
  showError: boolean = true
): Promise<T> {
  let lastError: any;
  
  for (let attempt = 1; attempt <= maxRetries; attempt++) {
    try {
      return await apiCall();
    } catch (error) {
      lastError = error;
      
      // 如果是最后一次尝试，或者是不应该重试的错误类型
      if (attempt === maxRetries || !shouldRetry(error)) {
        break;
      }
      
      // 等待后重试
      await new Promise(resolve => setTimeout(resolve, retryDelay * attempt));
    }
  }
  
  // 所有重试都失败了，处理最后的错误
  const errorInfo = ErrorHandler.handle(lastError, showError);
  throw errorInfo;
}

/**
 * 判断是否应该重试
 * @param error 错误对象
 * @returns 是否应该重试
 */
function shouldRetry(error: any): boolean {
  // 网络错误可以重试
  if (error?.request && !error?.response) {
    return true;
  }
  
  // 5xx服务器错误可以重试
  if (error?.response?.status >= 500) {
    return true;
  }
  
  // 429 请求过于频繁可以重试
  if (error?.response?.status === 429) {
    return true;
  }
  
  return false;
}