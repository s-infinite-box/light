# Design Document

## Overview

本设计文档描述了为 Light 密码管理应用实现 SQLite 数据库加密功能的技术方案。该功能将提供端到端的数据库加密，确保用户敏感数据的安全性，同时保持良好的用户体验。

## Architecture

### 高层架构

```mermaid
graph TB
    A[Tauri Frontend] --> B[Database Manager]
    B --> C[Encryption Service]
    B --> D[Configuration Manager]
    C --> E[SQLCipher/Encrypted SQLite]
    D --> F[Config Storage]
    
    subgraph "Security Layer"
        C
        G[Key Derivation]
        H[Memory Security]
    end
    
    C --> G
    C --> H
```

### 技术选型

1. **数据库加密**: SQLCipher - 提供透明的 SQLite 加密
2. **密钥派生**: PBKDF2 或 Argon2 - 从用户密码派生加密密钥
3. **内存安全**: zeroize crate - 安全清除内存中的敏感数据
4. **配置存储**: 加密的配置文件存储数据库路径和元数据

## Components and Interfaces

### 1. Database Manager (`DatabaseManager`)

负责管理数据库连接和加密状态的核心组件。

```rust
pub struct DatabaseManager {
    config: DatabaseConfig,
    connection: Option<DatabaseConnection>,
    encryption_key: Option<SecureString>,
}

impl DatabaseManager {
    pub async fn initialize_first_time(
        &mut self, 
        db_path: PathBuf, 
        password: SecureString
    ) -> Result<(), DatabaseError>;
    
    pub async fn authenticate(
        &mut self, 
        password: SecureString
    ) -> Result<(), DatabaseError>;
    
    pub async fn change_password(
        &mut self, 
        old_password: SecureString, 
        new_password: SecureString
    ) -> Result<(), DatabaseError>;
    
    pub fn get_connection(&self) -> Result<&DatabaseConnection, DatabaseError>;
}
```

### 2. Encryption Service (`EncryptionService`)

处理密钥派生和加密操作的服务。

```rust
pub struct EncryptionService;

impl EncryptionService {
    pub fn derive_key(
        password: &SecureString, 
        salt: &[u8]
    ) -> Result<SecureString, EncryptionError>;
    
    pub fn generate_salt() -> [u8; 32];
    
    pub fn verify_password(
        password: &SecureString, 
        stored_hash: &[u8], 
        salt: &[u8]
    ) -> Result<bool, EncryptionError>;
}
```

### 3. Configuration Manager (`ConfigManager`)

管理应用配置和数据库元数据。

```rust
pub struct ConfigManager;

impl ConfigManager {
    pub fn load_config() -> Result<Option<DatabaseConfig>, ConfigError>;
    
    pub fn save_config(config: &DatabaseConfig) -> Result<(), ConfigError>;
    
    pub fn is_first_run() -> bool;
    
    pub fn get_database_path() -> Option<PathBuf>;
}
```

### 4. UI Components

#### 首次设置对话框 (`DatabaseSetupDialog`)
- 数据库文件位置选择
- 密码输入和确认
- 设置验证和错误处理

#### 认证对话框 (`AuthenticationDialog`)
- 密码输入
- 错误提示和重试机制
- 忘记密码选项

#### 密码更改对话框 (`PasswordChangeDialog`)
- 当前密码验证
- 新密码输入和确认
- 进度指示器

## Data Models

### DatabaseConfig

```rust
#[derive(Serialize, Deserialize, Clone)]
pub struct DatabaseConfig {
    pub database_path: PathBuf,
    pub salt: [u8; 32],
    pub password_hash: Vec<u8>,
    pub created_at: DateTime<Utc>,
    pub last_accessed: DateTime<Utc>,
    pub version: u32,
}
```

### SecureString

```rust
pub struct SecureString {
    data: Vec<u8>,
}

impl SecureString {
    pub fn new(data: Vec<u8>) -> Self;
    pub fn as_bytes(&self) -> &[u8];
    pub fn len(&self) -> usize;
}

impl Drop for SecureString {
    fn drop(&mut self) {
        // 安全清除内存
        zeroize::Zeroize::zeroize(&mut self.data);
    }
}
```

## Error Handling

### 错误类型定义

```rust
#[derive(Debug, thiserror::Error)]
pub enum DatabaseError {
    #[error("Database not initialized")]
    NotInitialized,
    
    #[error("Authentication failed")]
    AuthenticationFailed,
    
    #[error("Database file not found: {path}")]
    FileNotFound { path: PathBuf },
    
    #[error("Permission denied: {path}")]
    PermissionDenied { path: PathBuf },
    
    #[error("Encryption error: {0}")]
    EncryptionError(#[from] EncryptionError),
    
    #[error("Database corruption detected")]
    CorruptionDetected,
    
    #[error("Too many failed attempts")]
    TooManyAttempts,
}

#[derive(Debug, thiserror::Error)]
pub enum EncryptionError {
    #[error("Key derivation failed")]
    KeyDerivationFailed,
    
    #[error("Invalid password format")]
    InvalidPasswordFormat,
    
    #[error("Encryption operation failed")]
    EncryptionFailed,
    
    #[error("Decryption operation failed")]
    DecryptionFailed,
}
```

### 错误处理策略

1. **认证失败**: 显示用户友好的错误消息，允许重试
2. **文件权限错误**: 提供替代路径选择
3. **数据库损坏**: 提供恢复选项或重新初始化
4. **加密错误**: 记录详细日志，显示通用错误消息

## Testing Strategy

### 单元测试

1. **EncryptionService 测试**
   - 密钥派生功能
   - 密码验证功能
   - 盐生成功能

2. **DatabaseManager 测试**
   - 首次初始化流程
   - 认证流程
   - 密码更改流程
   - 错误处理场景

3. **ConfigManager 测试**
   - 配置加载和保存
   - 首次运行检测
   - 路径验证

### 集成测试

1. **端到端加密流程**
   - 完整的设置和认证流程
   - 数据库操作的加密/解密
   - 密码更改后的数据访问

2. **错误场景测试**
   - 错误密码处理
   - 文件权限问题
   - 数据库损坏恢复

3. **安全性测试**
   - 内存泄漏检测
   - 密钥清除验证
   - 暴力破解防护

### 性能测试

1. **启动时间测试**: 确保加密不会显著影响应用启动速度
2. **数据库操作性能**: 测试加密对 CRUD 操作的性能影响
3. **内存使用测试**: 监控加密组件的内存占用

## Security Considerations

### 密钥管理

1. **密钥派生**: 使用 PBKDF2 或 Argon2，迭代次数至少 100,000 次
2. **盐值**: 每个数据库使用唯一的 32 字节随机盐
3. **内存安全**: 使用 `zeroize` crate 确保敏感数据从内存中安全清除

### 攻击防护

1. **暴力破解防护**: 失败尝试次数限制和临时锁定
2. **时序攻击防护**: 使用常量时间比较函数
3. **内存转储保护**: 避免敏感数据在内存中长时间存在

### 数据完整性

1. **数据库完整性检查**: 定期验证数据库文件完整性
2. **备份验证**: 备份文件的完整性和可恢复性验证
3. **版本兼容性**: 支持数据库格式版本升级

## Implementation Plan

### Phase 1: 核心加密功能
- 实现 EncryptionService
- 实现 DatabaseManager 基础功能
- 集成 SQLCipher

### Phase 2: 用户界面
- 实现首次设置对话框
- 实现认证对话框
- 集成到主应用流程

### Phase 3: 高级功能
- 实现密码更改功能
- 实现备份和恢复功能
- 添加安全增强功能

### Phase 4: 测试和优化
- 完整的测试套件
- 性能优化
- 安全审计

## Dependencies

### 新增依赖项

```toml
# 数据库加密
sqlcipher = "0.31"

# 密钥派生
argon2 = "0.5"

# 内存安全
zeroize = "1.7"

# 安全随机数
rand = "0.8"

# 时间处理
chrono = { version = "0.4", features = ["serde"] }

# 错误处理
thiserror = "1.0"
```

### 现有依赖项修改

需要将现有的 `sea-orm` 配置修改为支持 SQLCipher：

```toml
sea-orm = { version = "1", features = [
    "sqlx-sqlite",
    "sqlcipher",  # 新增
    "debug-print",
    "runtime-tokio-rustls",
    "default",
] }
```