# 启动 IAM 服务 - 完整指南

## 🚀 快速启动（3 步）

### 步骤 1: 启动基础设施

```bash
# 使用 Docker Compose 启动 PostgreSQL 和 Redis
docker-compose -f docker-compose.infrastructure.yml up -d

# 等待服务就绪（约 10 秒）
sleep 10

# 验证基础设施
docker-compose -f docker-compose.infrastructure.yml ps
```

### 步骤 2: 运行数据库迁移

```bash
# 运行所有 IAM 服务的数据库迁移
./scripts/migrate-database.sh iam-tenant
./scripts/migrate-database.sh iam-identity
./scripts/migrate-database.sh iam-access
```

### 步骤 3: 启动 IAM 服务

```bash
# 使用启动脚本（推荐）
./scripts/start-iam-services.sh

# 或手动启动（开发调试）
# 终端 1: cargo run -p iam-tenant
# 终端 2: cargo run -p iam-identity
# 终端 3: cargo run -p iam-access
```

### 验证服务

```bash
# 检查健康状态
curl http://localhost:51051/health  # iam-identity
curl http://localhost:51052/health  # iam-access
curl http://localhost:51053/health  # iam-tenant

# 预期输出
{"status":"healthy"}
```

## 📋 详细步骤

### 前提条件

确保已安装：
- Docker 和 Docker Compose
- Rust 和 Cargo
- Git

### 1. 克隆项目（如果还没有）

```bash
git clone <repository-url>
cd init
```

### 2. 检查准备情况

```bash
# 运行检查脚本
./scripts/check-iam-readiness.sh
```

### 3. 启动基础设施

#### 方式 A: 使用 Docker Compose（推荐）

```bash
# 启动 PostgreSQL 和 Redis
docker-compose -f docker-compose.infrastructure.yml up -d

# 查看日志
docker-compose -f docker-compose.infrastructure.yml logs -f

# 查看状态
docker-compose -f docker-compose.infrastructure.yml ps
```

#### 方式 B: 手动启动 Docker 容器

```bash
# PostgreSQL
docker run -d \
  --name erp-postgres \
  -e POSTGRES_PASSWORD=postgres \
  -e POSTGRES_DB=erp \
  -p 5432:5432 \
  postgres:15-alpine

# Redis
docker run -d \
  --name erp-redis \
  -p 6379:6379 \
  redis:7-alpine
```

#### 方式 C: 使用本地安装

```bash
# macOS
brew install postgresql@15 redis
brew services start postgresql@15
brew services start redis

# 创建数据库
createdb erp
```

### 4. 验证基础设施

```bash
# 检查 PostgreSQL
docker exec -it erp-postgres psql -U postgres -d erp -c "SELECT 1;"

# 检查 Redis
docker exec -it erp-redis redis-cli ping
```

### 5. 运行数据库迁移

```bash
# 方式 1: 使用迁移脚本（推荐）
./scripts/migrate-database.sh iam-tenant
./scripts/migrate-database.sh iam-identity
./scripts/migrate-database.sh iam-access

# 方式 2: 使用 sqlx-cli
cd services/iam-identity
sqlx migrate run --database-url "postgres://postgres:postgres@localhost:5432/erp"
cd ../..
```

### 6. 启动 IAM 服务

#### 方式 A: 使用启动脚本（推荐）

```bash
./scripts/start-iam-services.sh
```

**优点**:
- 自动检查基础设施
- 自动运行迁移
- 编译并启动所有服务
- 保存日志到 logs/ 目录
- 保存 PID 文件便于管理

#### 方式 B: 手动启动（开发调试）

```bash
# 终端 1: iam-tenant
cargo run -p iam-tenant

# 终端 2: iam-identity
cargo run -p iam-identity

# 终端 3: iam-access
cargo run -p iam-access
```

**优点**:
- 日志直接显示在终端
- 易于调试
- 可以单独重启服务

### 7. 验证服务启动

```bash
# 检查进程
ps aux | grep iam-

# 检查端口
lsof -i :50051  # iam-identity
lsof -i :50052  # iam-access
lsof -i :50053  # iam-tenant

# 检查健康状态
curl http://localhost:51051/health
curl http://localhost:51051/ready
curl http://localhost:51052/health
curl http://localhost:51052/ready
curl http://localhost:51053/health
curl http://localhost:51053/ready
```

## 🛑 停止服务

### 停止 IAM 服务

```bash
# 使用停止脚本
./scripts/stop-iam-services.sh

# 或手动停止
pkill iam-tenant
pkill iam-identity
pkill iam-access

# 或在终端按 Ctrl+C
```

### 停止基础设施

```bash
# 停止但保留数据
docker-compose -f docker-compose.infrastructure.yml stop

# 停止并删除容器（保留数据）
docker-compose -f docker-compose.infrastructure.yml down

# 停止并删除所有数据（危险！）
docker-compose -f docker-compose.infrastructure.yml down -v
```

## 📊 服务信息

| 服务 | gRPC 端口 | 健康检查端口 | 日志文件 |
|------|----------|-------------|---------|
| iam-tenant | 50053 | 51053 | logs/iam-tenant.log |
| iam-identity | 50051 | 51051 | logs/iam-identity.log |
| iam-access | 50052 | 51052 | logs/iam-access.log |

| 基础设施 | 端口 | 容器名 |
|---------|------|--------|
| PostgreSQL | 5432 | erp-postgres |
| Redis | 6379 | erp-redis |

## 🔍 故障排查

### 问题 1: 基础设施启动失败

```bash
# 查看容器日志
docker-compose -f docker-compose.infrastructure.yml logs postgres
docker-compose -f docker-compose.infrastructure.yml logs redis

# 重启容器
docker-compose -f docker-compose.infrastructure.yml restart
```

### 问题 2: 数据库连接失败

```bash
# 检查 PostgreSQL 是否运行
docker ps | grep postgres

# 测试连接
docker exec -it erp-postgres psql -U postgres -d erp -c "SELECT 1;"

# 查看配置
cat config/shared.toml | grep -A 2 '\[database\]'
```

### 问题 3: 迁移失败

```bash
# 查看迁移状态
docker exec -it erp-postgres psql -U postgres -d erp -c "SELECT * FROM _migrations ORDER BY version;"

# 重置数据库（危险！）
docker exec -it erp-postgres psql -U postgres -c "DROP DATABASE erp;"
docker exec -it erp-postgres psql -U postgres -c "CREATE DATABASE erp;"

# 重新运行迁移
./scripts/migrate-database.sh iam-identity
```

### 问题 4: 服务启动失败

```bash
# 查看日志
tail -f logs/iam-identity.log

# 检查端口占用
lsof -i :50051

# 检查配置
cat config/services/iam-identity.toml
```

## 📝 查看日志

```bash
# 实时查看所有服务日志
tail -f logs/iam-*.log

# 查看特定服务
tail -f logs/iam-identity.log

# 搜索错误
grep ERROR logs/iam-identity.log

# 查看最后 100 行
tail -n 100 logs/iam-identity.log
```

## 🔄 重启服务

```bash
# 重启所有服务
./scripts/stop-iam-services.sh
./scripts/start-iam-services.sh

# 重启单个服务（如果手动启动）
# 在对应终端按 Ctrl+C，然后重新运行
cargo run -p iam-identity
```

## 📚 相关文档

- [IAM_QUICK_START.md](IAM_QUICK_START.md) - 5 分钟快速启动
- [docs/IAM_STARTUP_TOML_ONLY.md](docs/IAM_STARTUP_TOML_ONLY.md) - 完整启动指南
- [docs/IAM_STARTUP_ISSUES.md](docs/IAM_STARTUP_ISSUES.md) - 问题诊断
- [README_CONFIG.md](README_CONFIG.md) - 配置说明

## 💡 提示

### 开发工作流

```bash
# 1. 启动基础设施（只需一次）
docker-compose -f docker-compose.infrastructure.yml up -d

# 2. 启动服务（每次开发）
cargo run -p iam-identity

# 3. 修改代码后重启
# Ctrl+C 停止，然后重新运行
cargo run -p iam-identity
```

### 性能优化

```bash
# 使用 release 模式（更快）
cargo build --release -p iam-identity
./target/release/iam-identity
```

### 调试模式

```bash
# 使用 trace 级别日志
RUST_LOG=trace cargo run -p iam-identity

# 或修改配置
vim config/local.toml
# [telemetry]
# log_level = "trace"
```

## ✅ 成功启动的标志

当你看到以下输出时，说明服务启动成功：

```
[INFO] Loading configuration from: config
[INFO] Service: iam-identity
[INFO] Environment: local
[INFO] PostgreSQL pool created
[INFO] Redis connection established
[INFO] gRPC server listening on 0.0.0.0:50051
[INFO] Health check server listening on 0.0.0.0:51051
```

健康检查返回：
```json
{"status":"healthy"}
```

就绪检查返回：
```json
{"status":"ready","checks":{"postgres":"ok","redis":"ok"}}
```

## 🎉 下一步

服务启动成功后，你可以：

1. **测试 API**
   ```bash
   # 使用 grpcurl
   grpcurl -plaintext localhost:50051 list
   ```

2. **查看 Metrics**
   ```bash
   curl http://localhost:51051/metrics
   ```

3. **开发新功能**
   - 修改代码
   - 重启服务
   - 测试功能

4. **启动其他服务**
   ```bash
   cargo run -p mdm-material
   ```

祝开发愉快！🚀
