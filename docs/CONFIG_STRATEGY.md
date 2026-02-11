# 配置管理策略 - 经验教训

## ⚠️ 重要教训

**Vault 在开发环境是灾难，只适合生产环境。**

详见：[经验教训文档](./LESSONS_LEARNED.md)

---

## 当前问题

### 问题 1：强制使用 Vault
```rust
if has_vault_credentials() {
    load_from_vault()  // 🔴 强制使用
} else {
    load_from_files()
}
```

**后果：**
- 开发者环境有 Vault 凭证 → 强制使用 Vault
- Vault 配置不完整 → 服务读取错误配置
- 40+ 微服务 → 配置地狱
- 新人上手困难

---

## 推荐方案：环境分离

### 核心原则

**开发环境 ≠ 生产环境**

不要试图让开发和生产用同一套配置管理方式！

```
开发环境：本地配置文件（简单优先）
生产环境：Vault（安全优先）
```

---

## 开发环境配置（推荐）

### 使用本地配置文件

```bash
# 1. 禁用 Vault
vim ~/.zshrc
# 注释掉：
# export VAULT_ADDR=...
# export VAULT_TOKEN=...

source ~/.zshrc

# 2. 直接运行服务
cargo run -p mdm-material

# 3. 自动使用：services/mdm-material/config/default.toml
```

**优点：**
- ✅ 简单直接
- ✅ 易于调试
- ✅ 新人友好
- ✅ 无外部依赖
- ✅ 配置即文档
- ✅ 40+ 服务无需额外配置

**缺点：**
- ❌ 敏感信息可能泄露（但开发环境无所谓）

---

## 生产环境配置（可选）

### 使用 Vault

```bash
# 显式启用 Vault
export USE_VAULT=true
export VAULT_ADDR=https://vault.prod.com
export VAULT_ROLE_ID=xxx
export VAULT_SECRET_ID=xxx

./服务名
```

**优点：**
- ✅ 集中管理
- ✅ 敏感信息加密
- ✅ 审计日志
- ✅ 动态更新

**缺点：**
- ❌ 复杂度高
- ❌ 依赖外部服务
- ❌ 需要为每个服务配置

---

## 推荐实施路径

### 阶段 1：修复当前问题（立即）

```bash
# 1. 为所有服务配置 Vault
./scripts/init-vault-all-services.sh local

# 2. 验证配置
vault kv get services/local/mdm-material/app

# 3. 运行服务
cargo run -p mdm-material
```

### 阶段 2：改进配置加载逻辑（短期）

修改 `crates/config/src/lib.rs`：

```rust
pub async fn load(config_dir: &str) -> Result<Self, ConfigError> {
    // 1. 检测配置源
    let has_vault = check_vault_credentials();
    
    if has_vault {
        // 2. 从 Vault 加载（带服务名检测）
        let config = Self::load_from_vault_with_fallback(config_dir).await?;
        
        // 3. 验证服务名是否匹配
        if !config.app_name.is_empty() {
            eprintln!("✅ Loaded config for: {}", config.app_name);
        } else {
            eprintln!("⚠️  Warning: app_name is empty in Vault config");
        }
        
        Ok(config)
    } else {
        // 4. 本地文件模式
        Self::load_from_files(config_dir).await
    }
}
```

### 阶段 3：统一配置管理（长期）

1. **所有环境使用 Vault**
2. **本地文件仅作为文档和测试**
3. **CI/CD 自动同步配置到 Vault**

---

## 最佳实践

### 开发环境

```bash
# 1. 配置 Vault 凭证（一次性）
export VAULT_ADDR=http://10.0.0.10:10018
export VAULT_TOKEN=hvs.xxx

# 2. 初始化服务配置（一次性）
./scripts/init-vault-mdm-material.sh

# 3. 正常开发
cargo run -p mdm-material
```

### 生产环境

```bash
# 1. 使用 AppRole 认证
export VAULT_ADDR=https://vault.prod.example.com
export VAULT_ROLE_ID=xxx
export VAULT_SECRET_ID=xxx

# 2. 启动服务（自动从 Vault 读取）
./mdm-material
```

---

## 特殊场景：数据库迁移

### 问题

```bash
# sqlx CLI 不支持从 Vault 读取配置
sqlx migrate run --database-url ???
```

### 解决方案：三层优先级

```
环境变量 > Vault > 本地配置文件
```

**实施：**

```bash
# 方法 1：使用迁移脚本（推荐）
./scripts/migrate-database.sh mdm-material run

# 方法 2：手动指定环境变量
DATABASE_URL=postgres://... sqlx migrate run

# 方法 3：从 Vault 读取到环境变量
export DATABASE_URL=$(vault kv get -field=url services/local/mdm-material/database)
sqlx migrate run
```

详见：[数据库迁移指南](./DATABASE_MIGRATION_GUIDE.md)

---

## 总结

**核心观点：**
1. ✅ 开发和生产**应该**用同一套配置管理方式
2. ✅ 既然有 Vault，就应该统一使用 Vault
3. ❌ 不应该频繁切换配置源
4. ✅ 本地文件可以保留作为文档和默认值
5. ✅ 环境变量作为最高优先级，用于工具和脚本

**配置优先级：**
```
环境变量 > Vault > 本地配置文件
```

**立即行动：**
```bash
# 1. 初始化 Vault 配置
bash scripts/init-vault-mdm-material.sh

# 2. 验证配置
vault kv get services/local/mdm-material/app

# 3. 运行迁移
./scripts/migrate-database.sh mdm-material run

# 4. 运行服务
cargo run -p mdm-material
```
