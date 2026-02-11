# IAM 服务启动总结

## 创建日期
2026-02-11

## 配置策略

### ✅ 采用：纯 TOML 配置
- 不使用 .env.local 文件
- 所有配置都在 TOML 文件中
- 适合本地开发环境

### 配置文件结构

```
config/
├── shared.toml              # 所有服务共享（数据库、Redis、JWT 等）
├── local.toml               # 本地环境特定配置
├── development.toml         # 开发服务器配置
├── staging.toml             # 预发布环境配置
├── production.toml          # 生产环境配置
└── services/
    ├── iam-tenant.toml      # 租户服务（app_name + port）
    ├── iam-identity.toml    # 身份服务（app_name + port）
    └── iam-access.toml      # 访问控制（app_name + port）
```

### 配置优先级

```
1. config/shared.toml          ← 最低优先级（默认值）
2. config/{env}.toml            ← 环境配置
3. config/services/{service}.toml ← 服务配置
4. 环境变量                     ← 最高优先级（可选覆盖）
```

## 创建的文档

### 1. IAM_QUICK_START.md（项目根目录）
**用途**: 5 分钟快速启动指南
**内容**:
- 前提条件检查
- 两种启动方式（脚本 vs 手动）
- 验证服务
- 常见问题

### 2. docs/IAM_STARTUP_TOML_ONLY.md
**用途**: 完整的纯 TOML 配置启动指南
**内容**:
- 详细的配置说明
- 逐步启动步骤
- 数据库迁移
- 故障排查
- 配置修改方法

### 3. docs/IAM_TESTS_REVIEW.md
**用途**: 测试文件审查报告
**内容**:
- 三个 IAM 服务的测试文件状态
- 两种测试策略对比
- 更新记录

### 4. docs/IAM_SERVICES_MIGRATION_COMPLETE.md
**用途**: IAM 服务迁移完成报告
**内容**:
- 配置迁移记录
- 代码变更
- 编译验证
- 测试文件更新

## 创建的脚本

### 1. scripts/start-iam-services.sh
**功能**: 一键启动所有 IAM 服务
**特性**:
- ✅ 检查基础设施（PostgreSQL、Redis）
- ✅ 检查端口占用
- ✅ 运行数据库迁移
- ✅ 编译服务（release 模式）
- ✅ 启动服务并验证健康状态
- ✅ 保存日志到 logs/ 目录
- ✅ 保存 PID 文件

**使用方法**:
```bash
./scripts/start-iam-services.sh
```

### 2. scripts/stop-iam-services.sh
**功能**: 停止所有 IAM 服务
**特性**:
- ✅ 读取 PID 文件
- ✅ 优雅停止进程
- ✅ 强制杀死未响应的进程
- ✅ 清理 PID 文件

**使用方法**:
```bash
./scripts/stop-iam-services.sh
```

## IAM 服务信息

### 服务列表

| 服务 | gRPC 端口 | 健康检查端口 | 职责 | 依赖 |
|------|----------|-------------|------|------|
| iam-tenant | 50053 | 51053 | 租户管理、订阅、配额 | PostgreSQL, Redis, Kafka(可选) |
| iam-identity | 50051 | 51051 | 用户注册、登录、JWT | PostgreSQL, Redis, Email, Kafka |
| iam-access | 50052 | 51052 | RBAC、权限检查 | PostgreSQL, Redis, Kafka |

### 启动顺序

**推荐顺序**（业务逻辑）:
1. iam-tenant（租户管理）
2. iam-identity（身份认证）
3. iam-access（访问控制）

**技术说明**: 三个服务没有相互依赖，可以并行启动。

## 启动方式对比

### 方式 1: 使用启动脚本（推荐）

```bash
./scripts/start-iam-services.sh
```

**优点**:
- ✅ 全自动化
- ✅ 检查完整
- ✅ 日志保存
- ✅ 易于管理

**缺点**:
- ❌ 调试稍难（日志在文件中）

### 方式 2: 手动启动

```bash
# 终端 1
cargo run -p iam-tenant

# 终端 2
cargo run -p iam-identity

# 终端 3
cargo run -p iam-access
```

**优点**:
- ✅ 日志直接显示
- ✅ 易于调试
- ✅ 可以单独重启

**缺点**:
- ❌ 需要多个终端
- ❌ 手动管理

## 配置示例

### config/shared.toml（已配置）

```toml
[database]
url = "postgres://postgres:postgres@localhost:5432/erp"
max_connections = 10

[redis]
url = "redis://localhost:6379"

[jwt]
secret = "dev-jwt-secret-change-in-production"
expires_in = 3600
refresh_expires_in = 604800

[mq.kafka]
bootstrap_servers = "localhost:9092"
```

### config/local.toml（已配置）

```toml
app_env = "local"

[telemetry]
log_level = "debug"
```

### config/services/iam-identity.toml（已配置）

```toml
app_name = "iam-identity"

[server]
host = "0.0.0.0"
port = 50051
```

## 验证清单

### 启动前检查
- [ ] PostgreSQL 已启动（localhost:5432）
- [ ] Redis 已启动（localhost:6379）
- [ ] 数据库 'erp' 已创建
- [ ] 端口 50051-50053 未被占用

### 启动后验证
- [ ] 三个服务进程都在运行
- [ ] gRPC 端口可访问（50051-50053）
- [ ] 健康检查端点返回正常（51051-51053）
- [ ] 日志没有错误信息

### 健康检查命令

```bash
# iam-identity
curl http://localhost:51051/health
curl http://localhost:51051/ready

# iam-access
curl http://localhost:51052/health
curl http://localhost:51052/ready

# iam-tenant
curl http://localhost:51053/health
curl http://localhost:51053/ready
```

**预期输出**:
```json
// /health
{"status":"healthy"}

// /ready
{"status":"ready","checks":{"postgres":"ok","redis":"ok"}}
```

## 常见问题和解决方案

### 1. 数据库连接失败

**错误**: `connection refused` 或 `password authentication failed`

**解决**:
```bash
# 检查 PostgreSQL
pg_isready -h localhost -p 5432

# 创建数据库
psql -h localhost -U postgres -c "CREATE DATABASE erp;"

# 修改配置（如果密码不对）
vim config/shared.toml
```

### 2. Redis 连接失败

**错误**: `Connection refused`

**解决**:
```bash
# 检查 Redis
redis-cli ping

# 启动 Redis
redis-server
```

### 3. 端口被占用

**错误**: `Address already in use`

**解决**:
```bash
# 查看占用进程
lsof -i :50051

# 杀死进程
kill -9 <PID>

# 或使用停止脚本
./scripts/stop-iam-services.sh
```

### 4. 迁移失败

**错误**: `migration failed`

**解决**:
```bash
# 检查数据库连接
psql -h localhost -U postgres -d erp -c "SELECT 1;"

# 重新运行迁移
./scripts/migrate-database.sh iam-identity

# 或手动运行
cd services/iam-identity
sqlx migrate run --database-url "postgres://postgres:postgres@localhost:5432/erp"
```

### 5. 编译错误

**错误**: `could not compile`

**解决**:
```bash
# 清理并重新编译
cargo clean
cargo build -p iam-identity

# 更新依赖
cargo update
```

## 日志管理

### 日志位置

使用启动脚本时，日志保存在：
```
logs/
├── iam-tenant.log
├── iam-identity.log
└── iam-access.log
```

### 查看日志

```bash
# 实时查看
tail -f logs/iam-identity.log

# 查看最后 100 行
tail -n 100 logs/iam-identity.log

# 搜索错误
grep ERROR logs/iam-identity.log
```

### 日志级别

修改 `config/local.toml`:
```toml
[telemetry]
log_level = "trace"  # trace, debug, info, warn, error
```

## 性能优化

### 使用 release 模式

```bash
# 编译
cargo build --release -p iam-tenant -p iam-identity -p iam-access

# 启动
./target/release/iam-identity
```

**优势**:
- 启动更快
- 运行更快
- 内存占用更少

### 调整连接池

修改 `config/shared.toml`:
```toml
[database]
max_connections = 20  # 根据负载调整
```

## 下一步

### 开发工作流
1. 修改代码
2. 停止服务（Ctrl+C 或停止脚本）
3. 重新启动服务
4. 测试功能

### 添加新服务
1. 参考 IAM 服务的结构
2. 创建服务配置文件
3. 运行数据库迁移
4. 启动服务

### 部署到其他环境

```bash
# 开发服务器
APP_ENV=development cargo run -p iam-identity

# 预发布环境
APP_ENV=staging cargo run -p iam-identity

# 生产环境
APP_ENV=production cargo run -p iam-identity
```

## 相关文档

- [IAM_QUICK_START.md](../IAM_QUICK_START.md) - 5 分钟快速启动
- [IAM_STARTUP_TOML_ONLY.md](./IAM_STARTUP_TOML_ONLY.md) - 完整启动指南
- [IAM_SERVICES_MIGRATION_COMPLETE.md](./IAM_SERVICES_MIGRATION_COMPLETE.md) - 迁移报告
- [IAM_TESTS_REVIEW.md](./IAM_TESTS_REVIEW.md) - 测试审查
- [README_CONFIG.md](../README_CONFIG.md) - 配置快速参考
- [ONBOARDING_GUIDE.md](./ONBOARDING_GUIDE.md) - 详细上手指南

## 总结

### 配置策略
✅ 采用纯 TOML 配置，不使用 .env 文件
✅ 配置集中管理，易于维护
✅ 支持多环境切换

### 启动方式
✅ 提供自动化启动脚本
✅ 支持手动启动（开发调试）
✅ 完整的健康检查

### 文档完善
✅ 快速启动指南
✅ 详细配置说明
✅ 故障排查手册

### 下一步工作
- 测试 IAM 服务功能
- 启动其他业务服务
- 开发新功能

IAM 服务已经可以正常启动和运行！🚀
