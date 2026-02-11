# IAM 服务启动顺序指南

## 服务概览

IAM (Identity and Access Management) 包含三个核心微服务:

| 服务 | 端口 | 健康检查端口 | 职责 | 依赖 |
|------|------|-------------|------|------|
| **iam-tenant** | 50053 | 51053 | 租户管理 | PostgreSQL, Redis, Kafka(可选) |
| **iam-identity** | 50051 | 51051 | 身份认证 | PostgreSQL, Redis, Email, Kafka |
| **iam-access** | 50052 | 51052 | 访问控制/RBAC | PostgreSQL, Redis, Kafka |

## 启动顺序

### 推荐顺序（业务逻辑）

虽然三个服务在技术上可以并行启动（无相互依赖），但从业务逻辑角度推荐按以下顺序启动：

```
1. iam-tenant   (租户管理 - 基础)
   ↓
2. iam-identity (用户认证 - 依赖租户)
   ↓
3. iam-access   (权限控制 - 依赖用户)
```

### 为什么这个顺序？

1. **iam-tenant 最先启动**
   - 管理租户（多租户系统的基础）
   - 其他服务的用户和权限都属于某个租户
   - 提供租户配置、订阅、配额管理

2. **iam-identity 其次**
   - 管理用户身份（注册、登录、认证）
   - 用户必须属于某个租户
   - 提供 JWT Token 生成和验证

3. **iam-access 最后**
   - 管理用户权限（RBAC、策略）
   - 权限控制基于已认证的用户
   - 提供统一的鉴权服务

## 快速启动

### 方式一：按顺序启动（推荐）

```bash
# 终端 1: 启动租户服务
cargo run -p iam-tenant

# 等待启动完成，看到 "gRPC server starting" 后...

# 终端 2: 启动身份服务
cargo run -p iam-identity

# 等待启动完成后...

# 终端 3: 启动访问控制服务
cargo run -p iam-access
```

### 方式二：并行启动（开发环境）

```bash
# 在不同终端同时启动（技术上可行）
cargo run -p iam-tenant &
cargo run -p iam-identity &
cargo run -p iam-access &
```

### 方式三：使用脚本启动

创建 `scripts/start-iam-services.sh`:

```bash
#!/bin/bash

echo "🚀 启动 IAM 服务..."

# 启动 iam-tenant
echo "1️⃣  启动 iam-tenant (端口 50053)..."
cargo run -p iam-tenant &
TENANT_PID=$!
sleep 5  # 等待启动

# 启动 iam-identity
echo "2️⃣  启动 iam-identity (端口 50051)..."
cargo run -p iam-identity &
IDENTITY_PID=$!
sleep 5  # 等待启动

# 启动 iam-access
echo "3️⃣  启动 iam-access (端口 50052)..."
cargo run -p iam-access &
ACCESS_PID=$!

echo "✅ 所有 IAM 服务已启动"
echo "   iam-tenant:   PID=$TENANT_PID   (http://localhost:50053)"
echo "   iam-identity: PID=$IDENTITY_PID (http://localhost:50051)"
echo "   iam-access:   PID=$ACCESS_PID   (http://localhost:50052)"
echo ""
echo "健康检查:"
echo "   curl http://localhost:51053/health  # iam-tenant"
echo "   curl http://localhost:51051/health  # iam-identity"
echo "   curl http://localhost:51052/health  # iam-access"
echo ""
echo "按 Ctrl+C 停止所有服务"

# 等待任意服务退出
wait
```

## 健康检查

### 检查服务是否启动成功

```bash
# iam-tenant
curl http://localhost:51053/health
curl http://localhost:51053/ready

# iam-identity
curl http://localhost:51051/health
curl http://localhost:51051/ready

# iam-access
curl http://localhost:51052/health
curl http://localhost:51052/ready
```

### 预期响应

- `/health` - 存活检查，始终返回 200
- `/ready` - 就绪检查，所有依赖正常时返回 200，否则 503

## 服务依赖详解

### iam-tenant 依赖

**必需:**
- PostgreSQL (数据库)
- Redis (缓存)

**可选:**
- Kafka (事件发布)
- Etcd (分布式锁)

**配置位置:**
- `config/shared.toml` - 数据库、Redis 配置
- `config/services/iam-tenant.toml` - 服务特定配置

### iam-identity 依赖

**必需:**
- PostgreSQL (用户数据)
- Redis (会话缓存)
- Email SMTP (邮件验证)
- Kafka (事件发布)

**可选:**
- ClickHouse (审计日志)
- Elasticsearch (用户搜索)
- MinIO (头像存储)
- Etcd (分布式锁)
- RabbitMQ (备选消息队列)
- Alertmanager (告警)

**配置位置:**
- `config/shared.toml` - 基础设施配置
- `config/services/iam-identity.toml` - 服务特定配置

### iam-access 依赖

**必需:**
- PostgreSQL (权限数据)
- Redis (权限缓存)
- Kafka (事件发布)

**可选:**
- ClickHouse (审计日志)
- Alertmanager (告警)
- Etcd (分布式锁)

**配置位置:**
- `config/shared.toml` - 基础设施配置
- `config/services/iam-access.toml` - 服务特定配置

## 数据库迁移

在首次启动服务前，需要运行数据库迁移：

```bash
# iam-tenant 迁移
./scripts/migrate-database.sh iam-tenant

# iam-identity 迁移
./scripts/migrate-database.sh iam-identity

# iam-access 迁移
./scripts/migrate-database.sh iam-access
```

## 初始化数据

### 创建超级管理员

```bash
# 启动所有 IAM 服务后，运行初始化脚本
./scripts/init-super-admin.sh
```

这会创建：
- 默认租户 (system)
- 超级管理员用户
- 基础角色和权限

## 故障排查

### 服务启动失败

**问题**: 配置加载失败
```
Error: Load(Error { ... kind: MissingField("app_name") ... })
```

**解决**: 确保配置文件存在
```bash
ls -la config/services/iam-*.toml
```

**问题**: 数据库连接失败
```
Error: Failed to connect to PostgreSQL
```

**解决**: 检查数据库配置和连接
```bash
# 测试数据库连接
psql $DATABASE_URL

# 检查配置
cat config/shared.toml | grep database
```

**问题**: Redis 连接失败
```
Error: Failed to connect to Redis
```

**解决**: 检查 Redis 服务
```bash
# 测试 Redis 连接
redis-cli ping

# 检查配置
cat config/shared.toml | grep redis
```

**问题**: Kafka 连接失败
```
Error: Failed to create Kafka publisher
```

**解决**: Kafka 是可选的，可以在配置中禁用或启动 Kafka 服务
```bash
# 检查 Kafka 配置
cat config/shared.toml | grep kafka

# 或启动 Kafka
docker-compose up -d kafka
```

### 端口冲突

**问题**: 端口已被占用
```
Error: Address already in use (os error 48)
```

**解决**: 检查端口占用
```bash
# 检查 gRPC 端口
lsof -i :50051
lsof -i :50052
lsof -i :50053

# 检查健康检查端口
lsof -i :51051
lsof -i :51052
lsof -i :51053
```

## 开发工作流

### 本地开发

```bash
# 1. 启动基础设施（PostgreSQL, Redis）
docker-compose up -d postgres redis

# 2. 运行数据库迁移
./scripts/migrate-database.sh iam-tenant
./scripts/migrate-database.sh iam-identity
./scripts/migrate-database.sh iam-access

# 3. 启动 IAM 服务
cargo run -p iam-tenant &
cargo run -p iam-identity &
cargo run -p iam-access &

# 4. 初始化数据
./scripts/init-super-admin.sh

# 5. 开始开发...
```

### 混合开发模式

如果开发服务器上已经运行了 IAM 服务：

```bash
# 使用开发环境配置（连接到开发服务器）
APP_ENV=development cargo run -p your-new-service

# IAM 服务已在开发服务器运行，本地只运行新服务
```

## 监控和日志

### 查看日志

```bash
# 设置日志级别
APP_TELEMETRY__LOG_LEVEL=debug cargo run -p iam-identity

# 或在配置文件中设置
# config/local.toml:
# [telemetry]
# log_level = "debug"
```

### Prometheus Metrics

```bash
# iam-tenant metrics
curl http://localhost:51053/metrics

# iam-identity metrics
curl http://localhost:51051/metrics

# iam-access metrics
curl http://localhost:51052/metrics
```

### 关键指标

- `postgres_pool_size` - 数据库连接池大小
- `postgres_pool_idle` - 空闲连接数
- `postgres_pool_active` - 活跃连接数
- `redis_connection_status` - Redis 连接状态
- `grpc_requests_total` - gRPC 请求总数
- `grpc_request_duration_ms` - 请求延迟

## 测试

### 单元测试

```bash
# 测试单个服务
cargo test -p iam-tenant
cargo test -p iam-identity
cargo test -p iam-access

# 测试所有 IAM 服务
cargo test -p iam-tenant -p iam-identity -p iam-access
```

### 集成测试

```bash
# 启动所有服务后，运行集成测试
cargo test --test integration_tests
```

## 生产部署

### Docker 部署

```bash
# 构建镜像
docker build -t iam-tenant:latest -f services/iam-tenant/Dockerfile .
docker build -t iam-identity:latest -f services/iam-identity/Dockerfile .
docker build -t iam-access:latest -f services/iam-access/Dockerfile .

# 运行容器
docker-compose up -d iam-tenant iam-identity iam-access
```

### Kubernetes 部署

```bash
# 应用配置
kubectl apply -f k8s/iam-tenant.yaml
kubectl apply -f k8s/iam-identity.yaml
kubectl apply -f k8s/iam-access.yaml

# 检查状态
kubectl get pods -l app=iam
```

## 总结

IAM 服务启动顺序：
1. ✅ **iam-tenant** (50053) - 租户管理基础
2. ✅ **iam-identity** (50051) - 用户认证
3. ✅ **iam-access** (50052) - 权限控制

记住：
- 三个服务技术上可以并行启动
- 推荐按业务逻辑顺序启动
- 确保基础设施（PostgreSQL, Redis）先启动
- 运行数据库迁移后再启动服务
- 使用健康检查端点验证服务状态
