# IAM 服务快速启动（5 分钟）

## 前提条件

确保以下服务已启动：
- PostgreSQL (localhost:5432, 用户: postgres, 密码: postgres)
- Redis (localhost:6379)

## 快速启动（推荐）

### 方式 1: 使用启动脚本（最简单）

```bash
# 一键启动所有 IAM 服务
./scripts/start-iam-services.sh

# 停止所有服务
./scripts/stop-iam-services.sh
```

脚本会自动：
- ✅ 检查基础设施
- ✅ 运行数据库迁移
- ✅ 编译服务
- ✅ 启动所有 IAM 服务
- ✅ 验证健康状态

### 方式 2: 手动启动

```bash
# 1. 创建数据库
psql -h localhost -U postgres -c "CREATE DATABASE erp;"

# 2. 运行迁移
./scripts/migrate-database.sh iam-tenant
./scripts/migrate-database.sh iam-identity
./scripts/migrate-database.sh iam-access

# 3. 启动服务（在不同终端）
cargo run -p iam-tenant      # 终端 1
cargo run -p iam-identity    # 终端 2
cargo run -p iam-access      # 终端 3
```

## 验证服务

```bash
# 检查健康状态
curl http://localhost:51051/health  # iam-identity
curl http://localhost:51052/health  # iam-access
curl http://localhost:51053/health  # iam-tenant

# 预期输出
{"status":"healthy"}
```

## 服务信息

| 服务 | gRPC 端口 | 健康检查 | 职责 |
|------|----------|---------|------|
| iam-tenant | 50053 | 51053 | 租户管理 |
| iam-identity | 50051 | 51051 | 身份认证 |
| iam-access | 50052 | 51052 | 访问控制 |

## 配置说明

所有配置都在 TOML 文件中，不需要 .env 文件：

```
config/
├── shared.toml              # 共享配置（数据库、Redis 等）
├── local.toml               # 本地环境配置
└── services/
    ├── iam-tenant.toml      # 租户服务配置
    ├── iam-identity.toml    # 身份服务配置
    └── iam-access.toml      # 访问控制配置
```

## 修改配置

### 修改数据库连接

```bash
# 编辑 config/shared.toml
vim config/shared.toml

# 修改数据库 URL
[database]
url = "postgres://your_user:your_password@your_host:5432/your_db"
```

### 修改服务端口

```bash
# 编辑服务配置
vim config/services/iam-identity.toml

# 修改端口
[server]
port = 50061
```

## 常见问题

### 数据库连接失败

```bash
# 检查 PostgreSQL
pg_isready -h localhost -p 5432

# 创建数据库
psql -h localhost -U postgres -c "CREATE DATABASE erp;"
```

### Redis 连接失败

```bash
# 检查 Redis
redis-cli ping

# 启动 Redis
redis-server
```

### 端口被占用

```bash
# 查看占用进程
lsof -i :50051

# 杀死进程
kill -9 <PID>
```

### 查看日志

```bash
# 如果使用启动脚本
tail -f logs/iam-identity.log

# 如果手动启动，日志在终端输出
```

## 停止服务

```bash
# 使用停止脚本
./scripts/stop-iam-services.sh

# 或者手动停止
pkill iam-tenant
pkill iam-identity
pkill iam-access

# 或者在终端按 Ctrl+C
```

## 详细文档

- 完整启动指南: [docs/IAM_STARTUP_TOML_ONLY.md](docs/IAM_STARTUP_TOML_ONLY.md)
- 配置说明: [README_CONFIG.md](README_CONFIG.md)
- 迁移指南: [docs/DATABASE_MIGRATION_GUIDE.md](docs/DATABASE_MIGRATION_GUIDE.md)

## 下一步

- 测试 API 调用
- 启动其他业务服务
- 开发新功能

祝开发愉快！🚀
