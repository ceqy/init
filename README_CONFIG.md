# 配置管理 - 最终方案

## TL;DR（太长不看版）

```bash
# 开发环境：禁用 Vault
vim ~/.zshrc
# 注释掉：
# export VAULT_ADDR=...
# export VAULT_TOKEN=...

source ~/.zshrc

# 运行任何服务
cargo run -p <服务名>
```

---

## 核心结论

### ❌ Vault 不适合开发环境

**原因：**
1. 40+ 微服务，配置工作量巨大
2. 配置不完整导致服务读错配置
3. 调试困难，配置来源不明确
4. 新人上手门槛高
5. 迁移工具不支持 Vault
6. 增加外部依赖

### ✅ 本地配置文件最适合开发

**原因：**
1. 简单直接，无需额外配置
2. 配置即文档，易于理解
3. 易于调试和修改
4. 新人友好，零门槛
5. 无外部依赖
6. 40+ 服务开箱即用

---

## 配置策略

### 开发环境（默认）

```
配置源：services/<服务名>/config/default.toml
```

**使用方法：**
```bash
# 1. 确保没有 Vault 环境变量
env | grep VAULT  # 应该没有输出

# 2. 直接运行
cargo run -p mdm-material

# 3. 自动使用本地配置
# Loading config from local files
# app_name=mdm-material
# port=50151
```

---

### 生产环境（可选）

```
配置源：Vault
```

**使用方法：**
```bash
# 显式启用 Vault
export USE_VAULT=true
export VAULT_ADDR=https://vault.prod.com
export VAULT_ROLE_ID=xxx
export VAULT_SECRET_ID=xxx

./服务名
```

---

## 常见问题

### Q: 为什么服务读取了错误的配置？

**症状：**
```
app_name=iam-tenant  # 但你运行的是 mdm-material
port=50053           # 端口冲突
```

**原因：**
你的环境中有 Vault 配置，但 Vault 中只有部分服务的配置。

**解决：**
```bash
# 禁用 Vault
vim ~/.zshrc
# 注释掉：
# export VAULT_ADDR=http://10.0.0.10:10018
# export VAULT_TOKEN=hvs.xxx

source ~/.zshrc
cargo run -p mdm-material
```

---

### Q: 数据库迁移怎么办？

**使用迁移脚本：**
```bash
./scripts/migrate-database.sh mdm-material run
```

**或者手动指定：**
```bash
cd services/mdm-material
sqlx migrate run --database-url postgres://postgres:postgres@localhost:5432/erp
```

---

### Q: 需要配置 40+ 个服务吗？

**不需要！**

每个服务都有自己的配置文件：
```
services/mdm-material/config/default.toml
services/iam-tenant/config/default.toml
services/iam-identity/config/default.toml
... 40+ 个配置文件
```

只需要：
```bash
cargo run -p <任何服务>
```

---

### Q: 生产环境怎么办？

**选项 1：使用 Vault**
```bash
export USE_VAULT=true
export VAULT_ADDR=https://vault.prod.com
export VAULT_ROLE_ID=xxx
export VAULT_SECRET_ID=xxx

./服务名
```

**选项 2：使用环境变量**
```bash
export DATABASE_URL=postgres://...
export REDIS_URL=redis://...
export APP_SERVER_PORT=50151

./服务名
```

**选项 3：使用云服务 Secrets Manager**
- AWS Secrets Manager
- Azure Key Vault
- GCP Secret Manager

---

## 配置优先级

```
环境变量 > 本地配置文件 > Vault（如果启用）
```

**示例：**
```bash
# 本地配置文件
# services/mdm-material/config/default.toml
[server]
port = 50151

# 环境变量覆盖
export APP_SERVER_PORT=60000

# 实际使用：60000
```

---

## 项目当前状态

### 配置加载逻辑

```rust
// crates/config/src/lib.rs
pub async fn load(config_dir: &str) -> Result<Self, ConfigError> {
    // 1. 加载 .env.local
    load_env_file();
    
    // 2. 检查 Vault 凭证
    let has_vault = check_vault_credentials();
    
    // 3. 如果有 Vault 凭证，使用 Vault
    if has_vault {
        return load_from_vault().await;
    }
    
    // 4. 否则使用本地配置文件（默认）
    load_from_files(config_dir).await
}
```

**问题：**
- ❌ 有 Vault 凭证就强制使用 Vault
- ❌ 没有显式控制开关

**建议改进：**
```rust
// 只有显式启用才使用 Vault
let use_vault = env::var("USE_VAULT")
    .ok()
    .and_then(|v| v.parse::<bool>().ok())
    .unwrap_or(false);  // 默认 false

if use_vault && has_vault_credentials() {
    load_from_vault().await
} else {
    load_from_files(config_dir).await  // 默认
}
```

---

## 经验教训

### 教训 1：不要过早优化

```
❌ "我们要用 Vault，因为生产环境需要"
✅ "开发环境用本地文件，生产环境再考虑"
```

### 教训 2：不要一刀切

```
❌ "所有环境都用同一套配置管理"
✅ "不同环境用不同的配置方式"
```

### 教训 3：简单性优先

```
❌ "配置集中管理，统一从 Vault 读取"
✅ "开发环境简单优先，生产环境安全优先"
```

### 教训 4：开发体验很重要

```
❌ "为了架构完美，牺牲开发体验"
✅ "开发体验优先，架构服务于开发"
```

---

## 相关文档

- [新人上手指南](./docs/ONBOARDING_GUIDE.md) - 第一天如何启动服务
- [经验教训](./docs/LESSONS_LEARNED.md) - Vault 配置的坑
- [配置策略](./docs/CONFIG_STRATEGY.md) - 详细的配置管理策略
- [数据库迁移](./docs/DATABASE_MIGRATION_GUIDE.md) - 迁移工具使用

---

## 快速参考

### 检查配置源

```bash
# 检查是否有 Vault 配置
env | grep VAULT

# 如果有输出，说明会使用 Vault
# 如果没有输出，说明会使用本地文件
```

### 禁用 Vault

```bash
# 方法 1：编辑 shell 配置（永久）
vim ~/.zshrc
# 注释掉 VAULT_* 变量
source ~/.zshrc

# 方法 2：临时禁用（当前终端）
unset VAULT_ADDR
unset VAULT_TOKEN
unset VAULT_ROLE_ID
unset VAULT_SECRET_ID
```

### 启用 Vault

```bash
# 设置环境变量
export USE_VAULT=true
export VAULT_ADDR=https://vault.example.com
export VAULT_ROLE_ID=xxx
export VAULT_SECRET_ID=xxx
```

### 查看服务配置

```bash
# 查看本地配置
cat services/mdm-material/config/default.toml

# 查看 Vault 配置（如果有）
vault kv get services/local/mdm-material/app
```

---

## 总结

**一句话：开发环境禁用 Vault，使用本地配置文件。**

**三步启动：**
```bash
# 1. 禁用 Vault
vim ~/.zshrc  # 注释 VAULT_*
source ~/.zshrc

# 2. 运行服务
cargo run -p mdm-material

# 3. 成功！
```

**核心原则：**
- ✅ 开发环境：简单优先
- ✅ 生产环境：安全优先
- ✅ 不要试图统一所有环境
- ✅ 开发体验很重要
