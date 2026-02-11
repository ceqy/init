# IAM 服务启动指南（纯 TOML 配置）

## 前提条件

### 1. 基础设施准备

确保以下服务已启动：

```bash
# PostgreSQL（端口 5432）
# 用户名: postgres
# 密码: postgres
# 数据库: erp

# Redis（端口 6379）
# 无密码

# Kafka（可选，端口 9092）
```

### 2. 验证基础设施

```bash
# 测试 PostgreSQL 连接
psql -h localhost -U postgres -d erp -c "SELECT 1;"

# 测试 Redis 连接
redis-cli ping

# 测试 Kafka（可选）
kafka-topics.sh --bootstrap-server localhost:9092 --list
```

## 配置文件说明

### 当前配置结构

```
config/
├── shared.toml              # 所有服务共享配置
├── local.toml               # 本地环境配置
└── services/
    ├── iam-tenant.toml      # 租户服务配置
    ├── iam-identity.toml    # 身份服务配置
    └── iam-access.toml      # 访问控制服务配置
```

### 配置内容

#### config/shared.toml（已配置好）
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

#### config/local.toml（已配置好）
```toml
app_env = "local"

[telemetry]
log_level = "debug"
```

#### config/services/iam-*.toml（已配置好）
```toml
# iam-tenant.toml
app_name = "iam-tenant"
[server]
host = "0.0.0.0"
port = 50053

# iam-identity.toml
app_name = "iam-identity"
[server]
host = "0.0.0.0"
port = 50051

# iam-access.toml
app_name = "iam-access"
[server]
host = "0.0.0.0"
port = 50052
```

## 启动步骤

### 步骤 1: 创建数据库

```bash
# 连接到 PostgreSQL
psql -h localhost -U postgres

# 创建数据库（如果不存在）
CREATE DATABASE erp;

# 退出
\q
```

### 步骤 2: 运行数据库迁移

#### 2.1 iam-tenant 迁移

```bash
# 方式 1: 使用迁移脚本
./scripts/migrate-database.sh iam-tenant

# 方式 2: 使用 sqlx-cli
cd services/iam-tenant
sqlx migrate run --database-url "postgres://postgres:postgres@localhost:5432/erp"
cd ../..

# 方式 3: 使用测试工具
cargo test --package iam-tenant --test migration_test run_migrations -- --ignored --nocapture
```

#### 2.2 iam-identity 迁移

```bash
# 方式 1: 使用迁移脚本
./scripts/migrate-database.sh iam-identity

# 方式 2: 使用 sqlx-cli
cd services/iam-identity
sqlx migrate run --database-url "postgres://postgres:postgres@localhost:5432/erp"
cd ../..
```

#### 2.3 iam-access 迁移

```bash
# 方式 1: 使用迁移脚本
./scripts/migrate-database.sh iam-access

# 方式 2: 使用 sqlx-cli
cd services/iam-access
sqlx migrate run --database-url "postgres://postgres:postgres@localhost:5432/erp"
cd ../..
```

### 步骤 3: 初始化超级管理员（可选）

```bash
# 为 iam-tenant 创建超级管理员租户
cargo run --package iam-tenant --bin init-super-admin
```

### 步骤 4: 启动服务

#### 推荐启动顺序

```bash
# 终端 1: 启动 iam-tenant（租户管理）
cargo run --package iam-tenant

# 终端 2: 启动 iam-identity（身份认证）
cargo run --package iam-identity

# 终端 3: 启动 iam-access（访问控制）
cargo run --package iam-access
```

#### 或者使用 release 模式（更快）

```bash
# 先编译
cargo build --release -p iam-tenant -p iam-identity -p iam-access

# 然后启动
./target/release/iam-tenant &
./target/release/iam-identity &
./target/release/iam-access &
```

### 步骤 5: 验证服务启动

#### 检查 gRPC 端口

```bash
# 检查服务是否监听
lsof -i :50051  # iam-identity
lsof -i :50052  # iam-access
lsof -i :50053  # iam-tenant
```

#### 检查健康端点

```bash
# iam-identity (gRPC: 50051, Health: 51051)
curl http://localhost:51051/health
curl http://localhost:51051/ready
curl http://localhost:51051/metrics

# iam-access (gRPC: 50052, Health: 51052)
curl http://localhost:51052/health
curl http://localhost:51052/ready

# iam-tenant (gRPC: 50053, Health: 51053)
curl http://localhost:51053/health
curl http://localhost:51053/ready
```

预期输出：
```json
// /health
{"status":"healthy"}

// /ready
{"status":"ready","checks":{"postgres":"ok","redis":"ok"}}
```

## 服务信息

| 服务 | gRPC 端口 | 健康检查端口 | 职责 |
|------|----------|-------------|------|
| iam-tenant | 50053 | 51053 | 租户管理、订阅、配额 |
| iam-identity | 50051 | 51051 | 用户注册、登录、JWT |
| iam-access | 50052 | 51052 | RBAC、权限检查 |

## 常见问题

### 1. 数据库连接失败

```bash
# 错误: connection refused
# 解决: 检查 PostgreSQL 是否启动
pg_isready -h localhost -p 5432

# 错误: password authentication failed
# 解决: 检查 config/shared.toml 中的密码是否正确
# 或者修改 PostgreSQL 的 pg_hba.conf 允许本地连接
```

### 2. Redis 连接失败

```bash
# 检查 Redis 是否启动
redis-cli ping

# 如果没有启动
redis-server
```

### 3. 端口被占用

```bash
# 查看占用端口的进程
lsof -i :50051

# 杀死进程
kill -9 <PID>

# 或者修改服务端口
vim config/services/iam-identity.toml
# 修改 port = 50051 为其他端口
```

### 4. 迁移失败

```bash
# 检查数据库是否存在
psql -h localhost -U postgres -l | grep erp

# 如果不存在，创建数据库
psql -h localhost -U postgres -c "CREATE DATABASE erp;"

# 重新运行迁移
./scripts/migrate-database.sh iam-identity
```

### 5. 编译错误

```bash
# 清理并重新编译
cargo clean
cargo build --package iam-identity

# 如果是依赖问题
cargo update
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
port = 50061  # 新端口
```

### 修改日志级别

```bash
# 编辑 config/local.toml
vim config/local.toml

# 修改日志级别
[telemetry]
log_level = "trace"  # trace, debug, info, warn, error
```

## 停止服务

```bash
# 如果在前台运行，按 Ctrl+C

# 如果在后台运行
pkill iam-tenant
pkill iam-identity
pkill iam-access

# 或者查找并杀死进程
ps aux | grep iam-
kill <PID>
```

## 开发工作流

### 修改代码后重启

```bash
# 停止服务（Ctrl+C）
# 重新编译并运行
cargo run --package iam-identity
```

### 查看日志

```bash
# 服务日志会输出到终端
# 如果需要保存日志
cargo run --package iam-identity 2>&1 | tee iam-identity.log
```

### 调试模式

```bash
# 使用 trace 级别日志
# 临时修改（不改文件）
RUST_LOG=trace cargo run --package iam-identity

# 或者修改 config/local.toml
[telemetry]
log_level = "trace"
```

## 下一步

### 测试 API

```bash
# 使用 grpcurl 测试（需要安装）
grpcurl -plaintext localhost:50051 list

# 或者编写客户端代码测试
```

### 添加更多服务

```bash
# 参考 IAM 服务的启动方式
# 启动其他业务服务
cargo run --package mdm-material
cargo run --package pm-po
```

### 部署到开发服务器

```bash
# 修改环境为 development
# 编辑 config/development.toml 指向开发服务器的基础设施
# 然后启动
APP_ENV=development cargo run --package iam-identity
```

## 总结

使用纯 TOML 配置的优势：
- ✅ 配置集中管理
- ✅ 不需要 .env 文件
- ✅ 启动简单直接
- ✅ 适合本地开发

启动命令总结：
```bash
# 1. 运行迁移
./scripts/migrate-database.sh iam-tenant
./scripts/migrate-database.sh iam-identity
./scripts/migrate-database.sh iam-access

# 2. 启动服务
cargo run -p iam-tenant &
cargo run -p iam-identity &
cargo run -p iam-access &

# 3. 验证
curl http://localhost:51051/health
curl http://localhost:51052/health
curl http://localhost:51053/health
```

祝开发愉快！🚀
