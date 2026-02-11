# 配置管理最终方案 - 完整总结

## 核心决策

经过讨论和迭代，我们得出以下结论：

### ❌ 不适合的方案

1. **Vault 在开发环境** - 配置复杂，维护困难
2. **分散配置** - 40+ 服务各自配置，重复且难以维护
3. **.env 文件** - 与配置文件重复，增加复杂度

### ✅ 最终方案

**集中配置 + 分层覆盖**

```
config/
├── shared.toml              # 共享配置（修改一次，所有服务生效）
├── local.toml               # 本地环境
├── development.toml         # 开发服务器
├── staging.toml             # 测试环境
├── production.toml          # 生产环境
└── services/                # 服务特定配置
    └── {service}.toml       # 只包含 app_name 和 port
```

---

## 配置优先级

```
环境变量 > 服务配置 > 环境配置 > 共享配置
```

---

## 使用场景

### 场景 1：本地开发（全部本地）

```bash
# 不需要任何配置
cargo run -p pm-po

# 配置来源：
# 1. config/shared.toml
# 2. config/local.toml
# 3. config/services/pm-po.toml
```

### 场景 2：混合开发（连接开发服务器）

```bash
# 设置环境变量
APP_ENV=development cargo run -p pm-po

# 配置来源：
# 1. config/shared.toml
# 2. config/development.toml  ← 数据库、Redis 指向开发服务器
# 3. config/services/pm-po.toml
```

### 场景 3：临时测试

```bash
# 临时覆盖数据库
APP_DATABASE_URL=postgres://test:5432/test cargo run -p pm-po
```

---

## 优势对比

| 操作 | 旧方案（分散配置） | 新方案（集中配置） |
|------|------------------|------------------|
| 修改数据库地址 | 修改 40+ 个文件 | 修改 1 个文件 |
| 添加新服务 | 复制完整配置 | 只配置 app_name 和 port |
| 切换环境 | 修改每个服务配置 | 修改 1 个环境变量 |
| 团队协作 | 配置不一致 | 配置统一 |

---

## 实施步骤

### 1. 创建集中配置

```bash
# 已完成
config/
├── shared.toml
├── local.toml
├── development.toml
├── staging.toml
└── production.toml
```

### 2. 生成服务配置

```bash
# 运行脚本
./scripts/gen-all-service-configs.sh

# 生成 40+ 个服务配置文件
config/services/
├── iam-identity.toml
├── iam-tenant.toml
├── mdm-material.toml
└── ...
```

### 3. 修改配置加载逻辑

需要修改 `crates/config/src/lib.rs`：

```rust
async fn load_from_files(service_name: &str) -> Result<Self, ConfigError> {
    let app_env = std::env::var("APP_ENV").unwrap_or_else(|_| "local".to_string());
    let project_root = find_project_root()?;

    let figment = Figment::new()
        .merge(Toml::file(format!("{}/config/shared.toml", project_root)))
        .merge(Toml::file(format!("{}/config/{}.toml", project_root, app_env)))
        .merge(Toml::file(format!("{}/config/services/{}.toml", project_root, service_name)))
        .merge(Env::prefixed("APP_").split("_"));

    let config: Self = figment.extract().map_err(Box::new)?;
    Ok(config)
}
```

### 4. 测试

```bash
# 测试本地开发
cargo run -p iam-identity

# 测试开发服务器
APP_ENV=development cargo run -p iam-identity

# 验证配置
./scripts/check-config.sh
```

---

## 配置文件内容

### shared.toml（共享配置）

```toml
# 所有服务共享的配置

[database]
url = "postgres://postgres:postgres@localhost:5432/erp"
max_connections = 10

[redis]
url = "redis://localhost:6379"

[etcd]
url = "http://localhost:2379"

[jwt]
secret = "dev-jwt-secret"
expires_in = 3600

[telemetry]
log_level = "debug"
```

### development.toml（开发服务器）

```toml
# 开发服务器配置（覆盖 shared.toml）

app_env = "development"

[database]
url = "postgres://postgres:postgres@10.0.0.10:5432/erp"

[redis]
url = "redis://10.0.0.10:6379"

[etcd]
url = "http://10.0.0.10:2379"
```

### services/pm-po.toml（服务特定）

```toml
# 只包含服务特定的配置

app_name = "pm-po"

[server]
host = "0.0.0.0"
port = 50301
```

---

## 维护指南

### 修改所有服务的配置

```bash
# 编辑共享配置
vim config/shared.toml

# 所有服务自动生效
```

### 修改特定环境的配置

```bash
# 编辑环境配置
vim config/development.toml

# 只影响该环境
```

### 添加新服务

```bash
# 创建服务配置
cat > config/services/new-service.toml << EOF
app_name = "new-service"

[server]
host = "0.0.0.0"
port = 50999
EOF
```

---

## 经验教训

### 1. Vault 不适合开发环境

- ❌ 配置复杂
- ❌ 维护困难
- ❌ 新人门槛高
- ✅ 只在生产环境使用

### 2. 配置应该集中管理

- ❌ 分散配置导致重复
- ❌ 修改困难
- ✅ 集中配置易于维护

### 3. 简单性优先

- ❌ 过度设计
- ✅ 开发体验优先
- ✅ 配置即文档

---

## 相关文档

| 文档 | 说明 |
|------|------|
| [config/README.md](../config/README.md) | 配置文件使用说明 |
| [CENTRALIZED_CONFIG.md](./CENTRALIZED_CONFIG.md) | 集中配置详细方案 |
| [LESSONS_LEARNED.md](./LESSONS_LEARNED.md) | Vault 配置的经验教训 |
| [ONBOARDING_GUIDE.md](./ONBOARDING_GUIDE.md) | 新人上手指南 |
| [DATABASE_MIGRATION_GUIDE.md](./DATABASE_MIGRATION_GUIDE.md) | 数据库迁移指南 |

---

## 快速参考

### 检查配置

```bash
./scripts/check-config.sh
```

### 生成服务配置

```bash
./scripts/gen-all-service-configs.sh
```

### 运行服务

```bash
# 本地开发
cargo run -p <服务名>

# 开发服务器
APP_ENV=development cargo run -p <服务名>

# 临时覆盖
APP_DATABASE_URL=postgres://... cargo run -p <服务名>
```

---

## 总结

**一句话：共享配置集中管理，服务配置按需覆盖，环境变量临时调整。**

**核心优势：**
1. ✅ 配置集中管理（修改一次，所有服务生效）
2. ✅ 环境隔离（不同环境使用不同配置）
3. ✅ 服务特定（每个服务只配置必要的部分）
4. ✅ 易于维护（配置清晰，修改简单）
5. ✅ 开发友好（无需 Vault，开箱即用）
