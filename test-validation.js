/**
 * 密码管理系统前端功能验证脚本
 * 
 * 此脚本验证核心功能的代码逻辑是否正确
 */

const fs = require('fs');
const path = require('path');

console.log('=== 密码管理系统前端功能验证 ===\n');

// 测试计数器
let totalTests = 0;
let passedTests = 0;
let failedTests = 0;

function test(name, fn) {
  totalTests++;
  try {
    fn();
    passedTests++;
    console.log(`✓ ${name}`);
  } catch (error) {
    failedTests++;
    console.log(`✗ ${name}`);
    console.log(`  错误: ${error.message}`);
  }
}

function assert(condition, message) {
  if (!condition) {
    throw new Error(message || '断言失败');
  }
}

// 1. 验证 API 接口定义
console.log('\n1. API 接口定义验证');
console.log('-------------------');

test('密码 API 接口应该存在', () => {
  const apiContent = fs.readFileSync('src/api/password.ts', 'utf8');
  
  assert(apiContent.includes('getPassword'), '缺少 getPassword 函数');
  assert(apiContent.includes('createPassword'), '缺少 createPassword 函数');
  assert(apiContent.includes('updatePassword'), '缺少 updatePassword 函数');
  assert(apiContent.includes('deletePassword'), '缺少 deletePassword 函数');
});

test('字典 API 接口应该存在', () => {
  const apiContent = fs.readFileSync('src/api/password.ts', 'utf8');
  
  assert(apiContent.includes('getDict'), '缺少 getDict 函数');
  assert(apiContent.includes('createDict'), '缺少 createDict 函数');
  assert(apiContent.includes('updateDict'), '缺少 updateDict 函数');
  assert(apiContent.includes('deleteDict'), '缺少 deleteDict 函数');
});

test('密码标签关联 API 接口应该存在', () => {
  const fs = require('fs');
  const apiContent = fs.readFileSync('src/api/password.ts', 'utf8');
  
  assert(apiContent.includes('queryPasswordTag'), '缺少 queryPasswordTag 函数');
  assert(apiContent.includes('createPasswordTag'), '缺少 createPasswordTag 函数');
  assert(apiContent.includes('deletePasswordTag'), '缺少 deletePasswordTag 函数');
  assert(apiContent.includes('createPasswordTags'), '缺少 createPasswordTags 函数');
  assert(apiContent.includes('updatePasswordTags'), '缺少 updatePasswordTags 函数');
  assert(apiContent.includes('getPasswordTags'), '缺少 getPasswordTags 函数');
});

// 2. 验证错误处理
console.log('\n2. 错误处理验证');
console.log('-------------------');

test('API 调用应该使用错误处理包装', () => {
  const fs = require('fs');
  const apiContent = fs.readFileSync('src/api/password.ts', 'utf8');
  
  assert(apiContent.includes('withErrorHandling'), '缺少 withErrorHandling 使用');
  assert(apiContent.includes('withBatchErrorHandling'), '缺少 withBatchErrorHandling 使用');
});

test('错误处理工具应该存在', () => {
  const fs = require('fs');
  const errorHandlerContent = fs.readFileSync('src/utils/errorHandler.ts', 'utf8');
  
  assert(errorHandlerContent.includes('ErrorHandler'), '缺少 ErrorHandler 类');
  assert(errorHandlerContent.includes('withErrorHandling'), '缺少 withErrorHandling 函数');
  assert(errorHandlerContent.includes('withBatchErrorHandling'), '缺少 withBatchErrorHandling 函数');
});

// 3. 验证组件结构
console.log('\n3. 组件结构验证');
console.log('-------------------');

test('密码管理页面应该存在', () => {
  const fs = require('fs');
  assert(fs.existsSync('src/views/encryption/password/index.vue'), '密码管理页面不存在');
  assert(fs.existsSync('src/views/encryption/password/create.vue'), '密码创建表单不存在');
  assert(fs.existsSync('src/views/encryption/password/columns.tsx'), '密码表格列定义不存在');
});

test('分类管理页面应该存在', () => {
  const fs = require('fs');
  assert(fs.existsSync('src/views/encryption/category/index.vue'), '分类管理页面不存在');
  assert(fs.existsSync('src/views/encryption/category/form.vue'), '分类表单不存在');
  assert(fs.existsSync('src/views/encryption/category/columns.tsx'), '分类表格列定义不存在');
});

test('标签管理页面应该存在', () => {
  const fs = require('fs');
  assert(fs.existsSync('src/views/encryption/tag/index.vue'), '标签管理页面不存在');
  assert(fs.existsSync('src/views/encryption/tag/form.vue'), '标签表单不存在');
  assert(fs.existsSync('src/views/encryption/tag/columns.tsx'), '标签表格列定义不存在');
});

test('标签选择器组件应该存在', () => {
  const fs = require('fs');
  assert(fs.existsSync('src/components/TagSelector/index.vue'), '标签选择器组件不存在');
});

// 4. 验证页面功能实现
console.log('\n4. 页面功能实现验证');
console.log('-------------------');

test('密码管理页面应该包含 CRUD 操作', () => {
  const fs = require('fs');
  const content = fs.readFileSync('src/views/encryption/password/index.vue', 'utf8');
  
  assert(content.includes('createPasswd'), '缺少创建密码函数');
  assert(content.includes('editPasswd'), '缺少编辑密码函数');
  assert(content.includes('onDelete'), '缺少删除密码引用');
  assert(content.includes('onChange'), '缺少刷新列表引用');
});

test('密码管理页面应该包含搜索功能', () => {
  const fs = require('fs');
  const content = fs.readFileSync('src/views/encryption/password/index.vue', 'utf8');
  
  assert(content.includes('username'), '缺少用户名搜索');
  assert(content.includes('category'), '缺少分类筛选');
  assert(content.includes('@change="onChange"'), '缺少搜索触发');
});

test('密码管理页面应该包含标签关联功能', () => {
  const fs = require('fs');
  const content = fs.readFileSync('src/views/encryption/password/index.vue', 'utf8');
  
  assert(content.includes('createPasswordTags'), '缺少创建标签关联');
  assert(content.includes('updatePasswordTags'), '缺少更新标签关联');
  assert(content.includes('getPasswordTags'), '缺少获取标签关联');
});

test('分类管理页面应该包含 CRUD 操作', () => {
  const fs = require('fs');
  const content = fs.readFileSync('src/views/encryption/category/index.vue', 'utf8');
  
  assert(content.includes('createCategory'), '缺少创建分类函数');
  assert(content.includes('editCategory'), '缺少编辑分类函数');
  assert(content.includes('onDelete'), '缺少删除分类引用');
});

test('标签管理页面应该包含 CRUD 操作', () => {
  const fs = require('fs');
  const content = fs.readFileSync('src/views/encryption/tag/index.vue', 'utf8');
  
  assert(content.includes('createTag'), '缺少创建标签函数');
  assert(content.includes('editTag'), '缺少编辑标签函数');
  assert(content.includes('onDelete'), '缺少删除标签引用');
});

// 5. 验证表单验证
console.log('\n5. 表单验证实现验证');
console.log('-------------------');

test('密码创建表单应该包含验证', () => {
  const fs = require('fs');
  const content = fs.readFileSync('src/views/encryption/password/create.vue', 'utf8');
  
  assert(content.includes('rules'), '缺少表单验证规则');
  assert(content.includes('formRef.validate'), '缺少表单验证调用');
});

test('分类表单应该包含验证', () => {
  const fs = require('fs');
  const content = fs.readFileSync('src/views/encryption/category/form.vue', 'utf8');
  
  assert(content.includes('rules'), '缺少表单验证规则');
});

test('标签表单应该包含验证', () => {
  const fs = require('fs');
  const content = fs.readFileSync('src/views/encryption/tag/form.vue', 'utf8');
  
  assert(content.includes('rules'), '缺少表单验证规则');
});

// 6. 验证响应式设计
console.log('\n6. 响应式设计验证');
console.log('-------------------');

test('页面应该包含响应式类名', () => {
  const fs = require('fs');
  const passwordContent = fs.readFileSync('src/views/encryption/password/index.vue', 'utf8');
  const categoryContent = fs.readFileSync('src/views/encryption/category/index.vue', 'utf8');
  const tagContent = fs.readFileSync('src/views/encryption/tag/index.vue', 'utf8');
  
  assert(
    passwordContent.includes('tablet-up') || passwordContent.includes('desktop-only'),
    '密码管理页面缺少响应式类名'
  );
  assert(
    categoryContent.includes('tablet-up') || categoryContent.includes('desktop-only'),
    '分类管理页面缺少响应式类名'
  );
  assert(
    tagContent.includes('tablet-up') || tagContent.includes('desktop-only'),
    '标签管理页面缺少响应式类名'
  );
});

test('响应式样式应该存在', () => {
  const fs = require('fs');
  assert(fs.existsSync('src/style/responsive.scss'), '响应式样式文件不存在');
  
  const content = fs.readFileSync('src/style/responsive.scss', 'utf8');
  assert(content.includes('tablet-up'), '缺少 tablet-up 样式');
  assert(content.includes('desktop-only'), '缺少 desktop-only 样式');
});

// 7. 验证导航配置
console.log('\n7. 导航配置验证');
console.log('-------------------');

test('加密模块导航应该包含所有页面', () => {
  const fs = require('fs');
  const content = fs.readFileSync('src/views/encryption/list.tsx', 'utf8');
  
  assert(content.includes('密码管理') || content.includes('password'), '缺少密码管理导航');
  assert(content.includes('分类管理') || content.includes('category'), '缺少分类管理导航');
  assert(content.includes('标签管理') || content.includes('tag'), '缺少标签管理导航');
});

// 输出测试结果
console.log('\n=== 测试结果汇总 ===');
console.log(`总测试数: ${totalTests}`);
console.log(`通过: ${passedTests}`);
console.log(`失败: ${failedTests}`);
console.log(`成功率: ${((passedTests / totalTests) * 100).toFixed(2)}%`);

if (failedTests === 0) {
  console.log('\n✓ 所有测试通过！');
  process.exit(0);
} else {
  console.log('\n✗ 部分测试失败，请检查上述错误信息。');
  process.exit(1);
}
