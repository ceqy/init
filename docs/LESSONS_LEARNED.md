# 经验教训：配置管理的坑

## 核心教训

### ❌ Vault 在开发环境是灾难

**问题：**
1. 40+ 微服务，每个都要配置 Vault
2. 配置不完整导致服务读错配置
3. 新人上手困难（需要理解 Vault）
4. 调试困难（配置来源不明确）
5. 迁移工具不支持 Vault
6. 本地开发依赖外部服务

**结论：**
> **Vault 只适合生产环境，不适合开发环境。**

---

## 正确的配置策略

### 开发环境

```
本地配置文件（services/*/config/*.toml）
```

**优点：**
- ✅ 简单直接
- ✅ 易于调试
- ✅ 新人友好
- ✅ 无外部依赖
- ✅ 配置即文档

**缺点：**
- ❌ 敏感信息可能泄露（但开发环境无所谓）

---

### 生产环境

```
Vault 集中配置管理
```

**优点：**
- ✅ 集中管理
- ✅ 敏感信息加密
- ✅ 审计日志
- ✅ 动态更新

**缺点：**
- ❌ 复杂度高
- ❌ 依赖外部服务

---

## 配置管理的最佳实践

### 原则 1：环境分离

```
开发环境 ≠ 生产环境
```

**不要试图让开发和生产用同一套配置管理方式！**

- 开发环境：简单优先（本地文件）
- 生产环境：安全优先（Vault）

---

### 原则 2：默认本地，可选 Vault

```rust
// ✅ 正确的设计
if explicitly_enabled_vault() {
    use_vault()
} else {
    use_local_files()  // 默认
}

// ❌ 错误的设计
if has_vault_credentials() {
    use_vault()  // 强制使用
} else {
    use_local_files()
}
```

**为什么？**
- 开发者可能有 Vault 凭证（用于其他项目）
- 不应该因为有凭证就强制使用 Vault
- 应该显式选择配置源

---

### 原则 3：环境变量作为逃生舱

```
环境变量 > 任何配置源
```

**用途：**
- CI/CD 环境
- 临时覆盖
- 工具和脚本（如数据库迁移）

---

## 当前项目的配置逻辑

### 现状（有问题）

```rust
// crates/config/src/lib.rs
if has_vault_credentials() {
    use_vault()  // ❌ 强制使用
} else {
    use_local_files()
}
```

**问题：**
- 开发者环境有 Vault 凭证 → 强制使用 Vault
- Vault 配置不完整 → 服务读错配置
- 40+ 服务 → 配置地狱

---

### 建议改进

```rust
// 方案 1：显式启用（推荐）
let use_vault = env::var("USE_VAULT")
    .ok()
    .and_then(|v| v.parse::<bool>().ok())
    .unwrap_or(false);  // 默认 false

if use_vault && has_vault_credentials() {
    use_vault()
} else {
    use_local_files()  // 默认
}

// 方案 2：环境检测
let env = env::var("APP_ENV").unwrap_or("development".to_string());

if env == "production" && has_vault_credentials() {
    use_vault()
} else {
    use_local_files()
}
```

---

## 实际影响

### 开发体验对比

**使用 Vault（当前）：**
```bash
# 1. 配置 Vault 凭证
export VAULT_ADDR=...
export VAULT_TOKEN=...

# 2. 为每个服务配置 Vault（40+ 次）
vault kv put services/local/service1/...
vault kv put services/local/service2/...
# ... 40+ 次

# 3. 启动服务
cargo run -p service1

# 4. 出问题了？
# - 检查 Vault 配置
# - 检查环境变量
# - 检查服务名是否匹配
# - 检查路径是否正确
# 😫 调试困难
```

**使用本地文件（建议）：**
```bash
# 1. 启动服务
cargo run -p service1

# 2. 出问题了？
# - 打开 services/service1/config/default.toml
# - 修改配置
# - 重启服务
# ✅ 简单直接
```

---

## 微服务配置管理的反模式

### 反模式 1：过早优化

```
❌ "我们要用 Vault，因为生产环境需要"
✅ "开发环境用本地文件，生产环境再考虑 Vault"
```

### 反模式 2：一刀切

```
❌ "所有环境都用同一套配置管理"
✅ "不同环境用不同的配置管理方式"
```

### 反模式 3：配置集中化

```
❌ "所有配置都放 Vault，统一管理"
✅ "开发配置放本地，生产配置放 Vault"
```

### 反模式 4：强制依赖

```
❌ "有 Vault 凭证就必须用 Vault"
✅ "显式选择是否使用 Vault"
```

---

## 其他项目的做法

### Spring Boot

```yaml
# application.yml（本地）
spring:
  datasource:
    url: jdbc:postgresql://localhost:5432/db

# application-prod.yml（生产）
spring:
  cloud:
    vault:
      enabled: true
```

**特点：**
- 默认本地配置
- 生产环境显式启用 Vault

---

### Kubernetes

```yaml
# ConfigMap（开发）
apiVersion: v1
kind: ConfigMap
data:
  database_url: "postgres://localhost:5432/db"

# Secret（生产）
apiVersion: v1
kind: Secret
data:
  database_url: <base64-encoded>
```

**特点：**
- 开发用 ConfigMap（明文）
- 生产用 Secret（加密）

---

### 12-Factor App

> **配置应该从环境中读取，而不是硬编码。**

**但是：**
- 开发环境：环境变量 = 本地文件
- 生产环境：环境变量 = Vault/Secrets Manager

---

## 建议的配置策略

### 开发环境

```bash
# 1. 使用本地配置文件
services/*/config/default.toml

# 2. 可选：使用 .env.local 覆盖
DATABASE_URL=postgres://...

# 3. 禁用 Vault
# 不设置 VAULT_* 环境变量
```

### 测试环境

```bash
# 1. 使用环境变量（从 CI secrets）
DATABASE_URL=$CI_DATABASE_URL

# 2. 或者使用 Vault（可选）
USE_VAULT=true
VAULT_ADDR=...
```

### 生产环境

```bash
# 1. 使用 Vault
USE_VAULT=true
VAULT_ADDR=https://vault.prod.com
VAULT_ROLE_ID=...
VAULT_SECRET_ID=...

# 2. 或者使用云服务的 Secrets Manager
# AWS Secrets Manager
# Azure Key Vault
# GCP Secret Manager
```

---

## 总结

### 核心观点

1. **Vault 不适合开发环境**
   - 复杂度高
   - 配置繁琐
   - 调试困难
   - 新人不友好

2. **本地配置文件最适合开发**
   - 简单直接
   - 易于调试
   - 配置即文档
   - 无外部依赖

3. **不要试图统一所有环境**
   - 开发环境和生产环境需求不同
   - 简单性 vs 安全性的权衡
   - 一刀切会导致两边都不好

4. **环境变量是最好的逃生舱**
   - 可以覆盖任何配置源
   - 适用于 CI/CD
   - 适用于工具和脚本

### 行动建议

**立即行动：**
```bash
# 1. 禁用 Vault（开发环境）
vim ~/.zshrc
# 注释掉：
# export VAULT_ADDR=...
# export VAULT_TOKEN=...

source ~/.zshrc

# 2. 使用本地配置
cargo run -p <任何服务>

# 3. 成功！
```

**长期改进：**
1. 修改配置加载逻辑，默认使用本地文件
2. 只在生产环境启用 Vault
3. 更新文档，明确说明配置策略
4. 培训团队，避免过度设计

---

## 引用

> "Premature optimization is the root of all evil."  
> — Donald Knuth

> "Make it work, make it right, make it fast."  
> — Kent Beck

> "Simplicity is the ultimate sophistication."  
> — Leonardo da Vinci

---

**教训：不要为了"最佳实践"而牺牲开发体验。**
