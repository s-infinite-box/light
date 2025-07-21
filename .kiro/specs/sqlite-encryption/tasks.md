# Implementation Plan

- [ ] 1. 设置项目依赖和基础结构
  - 在 Cargo.toml 中添加 SQLCipher、Argon2、zeroize 等加密相关依赖
  - 创建 encryption 模块目录结构
  - 配置 sea-orm 支持 SQLCipher
  - _Requirements: 1.4, 3.1, 6.5_

- [ ] 2. 实现核心加密服务
- [ ] 2.1 创建 SecureString 安全字符串类型
  - 实现 SecureString 结构体，支持安全内存管理
  - 实现 Drop trait 确保内存安全清除
  - 添加基础方法：new, as_bytes, len
  - 编写 SecureString 单元测试
  - _Requirements: 6.1, 6.2_

- [ ] 2.2 实现 EncryptionService 密钥派生功能
  - 实现 derive_key 方法使用 Argon2 进行密钥派生
  - 实现 generate_salt 方法生成安全随机盐值
  - 实现 verify_password 方法进行密码验证
  - 添加常量时间比较防止时序攻击
  - 编写 EncryptionService 单元测试
  - _Requirements: 6.5, 6.6_

- [ ] 3. 实现配置管理系统
- [ ] 3.1 创建 DatabaseConfig 数据模型
  - 定义 DatabaseConfig 结构体包含路径、盐值、哈希等字段
  - 实现序列化和反序列化功能
  - 添加配置版本管理支持
  - _Requirements: 1.6, 4.5_

- [ ] 3.2 实现 ConfigManager 配置管理器
  - 实现 load_config 方法从文件加载配置
  - 实现 save_config 方法保存配置到文件
  - 实现 is_first_run 方法检测首次运行
  - 实现 get_database_path 方法获取数据库路径
  - 添加配置文件加密保护
  - 编写 ConfigManager 单元测试
  - _Requirements: 1.1, 1.6_

- [ ] 4. 实现数据库管理器
- [ ] 4.1 创建 DatabaseManager 核心结构
  - 定义 DatabaseManager 结构体管理连接和加密状态
  - 实现基础的构造函数和状态管理方法
  - 添加连接池管理功能
  - _Requirements: 3.1, 3.3_

- [ ] 4.2 实现首次数据库初始化功能
  - 实现 initialize_first_time 方法创建加密数据库
  - 添加数据库文件路径验证和权限检查
  - 实现数据库表结构初始化
  - 添加初始化失败的回滚机制
  - 编写首次初始化的单元测试
  - _Requirements: 1.2, 1.3, 1.4, 1.5_

- [ ] 4.3 实现数据库认证功能
  - 实现 authenticate 方法验证用户密码并连接数据库
  - 添加失败重试机制和锁定保护
  - 实现数据库连接状态管理
  - 添加认证超时处理
  - 编写认证功能的单元测试
  - _Requirements: 2.1, 2.2, 2.3, 2.4, 2.5_

- [ ] 4.4 实现密码更改功能
  - 实现 change_password 方法重新加密数据库
  - 添加原密码验证和新密码确认
  - 实现数据库重加密过程
  - 添加密码更改失败的恢复机制
  - 编写密码更改的单元测试
  - _Requirements: 4.1, 4.2, 4.3, 4.4, 4.5, 4.6_

- [ ] 5. 修改现有数据库连接逻辑
- [ ] 5.1 更新 light_common 配置模块
  - 修改 get_sqlite_conn 函数支持加密数据库连接
  - 更新 get_sqlite_db_url 函数支持 SQLCipher 连接字符串
  - 添加加密数据库的连接参数配置
  - 保持向后兼容性处理
  - _Requirements: 3.1, 3.2_

- [ ] 5.2 集成 DatabaseManager 到应用启动流程
  - 修改 light_service 启动逻辑使用 DatabaseManager
  - 添加数据库初始化检查到应用启动过程
  - 实现优雅的错误处理和用户提示
  - 确保服务启动的原子性
  - _Requirements: 2.6, 3.4_

- [ ] 6. 实现前端用户界面
- [ ] 6.1 创建数据库设置对话框组件
  - 创建 DatabaseSetupDialog Vue 组件
  - 实现文件路径选择器集成系统文件对话框
  - 添加密码输入字段和强度验证
  - 实现密码确认和一致性检查
  - 添加设置进度指示器和错误提示
  - _Requirements: 1.1, 1.2, 1.3_

- [ ] 6.2 创建认证对话框组件
  - 创建 AuthenticationDialog Vue 组件
  - 实现密码输入字段和显示/隐藏功能
  - 添加错误提示和重试计数显示
  - 实现忘记密码选项和帮助信息
  - 添加认证进度指示器
  - _Requirements: 2.1, 2.2, 2.3, 2.4_

- [ ] 6.3 创建密码更改对话框组件
  - 创建 PasswordChangeDialog Vue 组件
  - 实现当前密码验证输入字段
  - 添加新密码输入和确认字段
  - 实现密码强度检查和提示
  - 添加更改进度指示器和成功提示
  - _Requirements: 4.1, 4.2, 4.6_

- [ ] 7. 实现 Tauri 命令接口
- [ ] 7.1 创建数据库管理相关的 Tauri 命令
  - 实现 setup_database 命令处理首次设置
  - 实现 authenticate_database 命令处理认证
  - 实现 change_database_password 命令处理密码更改
  - 实现 check_database_status 命令检查数据库状态
  - 添加命令参数验证和错误处理
  - _Requirements: 1.4, 2.2, 4.3_

- [ ] 7.2 实现文件系统操作命令
  - 实现 select_database_path 命令打开文件选择对话框
  - 实现 validate_database_path 命令验证路径权限
  - 实现 backup_database 命令创建数据库备份
  - 实现 restore_database 命令恢复数据库备份
  - 添加文件操作的安全检查
  - _Requirements: 1.2, 1.5, 5.1, 5.2, 5.3, 5.4, 5.5, 5.6_

- [ ] 8. 集成到应用主流程
- [ ] 8.1 修改应用启动逻辑
  - 更新 main.ts 添加数据库状态检查
  - 实现首次运行检测和设置对话框显示
  - 添加认证对话框到启动流程
  - 实现认证成功后的主界面加载
  - 处理认证失败和应用退出逻辑
  - _Requirements: 1.1, 2.1, 2.6_

- [ ] 8.2 添加设置页面集成
  - 在设置页面添加密码更改选项
  - 实现数据库备份和恢复功能入口
  - 添加数据库状态信息显示
  - 实现数据库路径更改功能
  - _Requirements: 4.1, 5.1, 5.6_

- [ ] 9. 实现错误处理和用户体验
- [ ] 9.1 创建统一错误处理系统
  - 定义 DatabaseError 和 EncryptionError 错误类型
  - 实现错误消息的国际化支持
  - 创建用户友好的错误提示组件
  - 添加错误恢复建议和操作指导
  - _Requirements: 2.3, 2.4, 2.5, 6.4_

- [ ] 9.2 实现安全增强功能
  - 添加失败尝试计数和临时锁定机制
  - 实现会话超时和自动锁定功能
  - 添加数据库完整性检查
  - 实现安全日志记录（不包含敏感信息）
  - _Requirements: 2.4, 6.4_

- [ ] 10. 编写测试套件
- [ ] 10.1 创建单元测试
  - 为 EncryptionService 编写完整单元测试
  - 为 DatabaseManager 编写单元测试覆盖所有方法
  - 为 ConfigManager 编写单元测试
  - 为 UI 组件编写 Vue 测试
  - 确保测试覆盖率达到 90% 以上
  - _Requirements: All requirements_

- [ ] 10.2 创建集成测试
  - 编写端到端加密流程测试
  - 创建错误场景和恢复测试
  - 实现性能基准测试
  - 添加安全性测试（内存泄漏、密钥清除）
  - 创建跨平台兼容性测试
  - _Requirements: All requirements_

- [ ] 11. 文档和部署准备
- [ ] 11.1 创建用户文档
  - 编写数据库加密功能使用指南
  - 创建故障排除和常见问题文档
  - 添加安全最佳实践建议
  - 创建数据迁移和备份指导
  - _Requirements: 1.1, 2.1, 4.1, 5.1_

- [ ] 11.2 准备发布版本
  - 进行完整的功能测试和验证
  - 执行安全审计和漏洞扫描
  - 优化性能和内存使用
  - 准备发布说明和更新日志
  - 创建数据库迁移脚本（如需要）
  - _Requirements: All requirements_