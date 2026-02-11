# IAM 服务启动方案 - 完整总结

## 创建日期
2026-02-11

## 方案概述

已为 IAM 服务创建完整的启动方案，采用**纯 TOML 配置**，不依赖 .env 文件。

## 创建的文件

### 1. 文档（7 个）

| 文件 | 用途 | 位置 |
|------|------|------|
| **IAM_QUICK_START.md** | 5 分钟快速启动 | 项目根目录 |
| **START_IAM_SERVICES.md** | 完整启动指南 | 项目根目录 |
| **docs/IAM_STARTUP_TOML_ONLY.md** | 纯 TOML 配置详解 | docs/ |
| **docs/IAM_STARTUP_ISSUES.md** | 问题诊断和解决 | docs/ |
| **docs/IAM_STARTUP_SUMMARY.md** | 启动方案总结 | docs/ |
| **docs/IAM_TESTS_REVIEW.md** | 测试文件审查 | docs/ |
| **docs/IAM_SERVICES_MIGRATION_COMPLETE.md** | 迁移完成报告 | docs/ |

### 2. 脚本（3 个）

| 脚本 | 功能 | 位置 |
|------|------|------|
| **start-iam-services.sh** | 一键启动所有 IAM 服务 | scripts/ |
| **stop-iam-services.sh** | 停止所有 IAM 服务 | scripts/ |
| **check-iam-readiness.sh** | 启动前检查 | scripts/ |

### 3. 配置文件（1 个）

| 文件 | 用途 | 位置 |
|------|------|------|
| **docker-compose.infrastructure.yml** | 基础设施启动 | 项目根目录 |

## 检查结果

### ✅ 已就绪

1. **配置文件完整**
   - config/shared.toml ✅
   - config/local.toml ✅
   - config/services/iam-tenant.toml ✅
   - config/services/iam-identity.toml ✅
   - config/services/iam-access.toml ✅

2. **服务编译通过**
   - iam-tenant ✅
   - iam-identity ✅
   - iam-access ✅

3. **端口空闲**
   - 50051 (iam-identity) ✅
   - 50052 (iam-access) ✅
   - 50053 (iam-tenant) ✅

4. **数据库迁移文件完整**
   - iam-tenant: 14 个迁移文件 ✅
   - iam-identity: 24 个迁移文件 ✅
   - iam-access: 8 个迁移文件 ✅

### ⚠️ 需要确认

1. **PostgreSQL** - 需要手动确认是否已启动
2. **Redis** - 需要手动确认是否已启动
3. **数据库迁移** - 需要运行迁移脚本

## 启动方式

### 方式 1: 完全自动化（推荐）

```bash
# 1. 启动基础设施
docker-compose -f docker-compose.infrastructure.yml up -d

# 2. 等待就绪
sleep 10

# 3. 运行迁移
./scripts/migrate-database.sh iam-tenant
./scripts/migrate-database.sh iam-identity
./scripts/migrate-database.sh iam-access

# 4. 启动服务
./scripts/start-iam-services.sh

# 5. 验证
curl http://localhost:51051/health
```

### 方式 2: 手动启动（开发调试）

```bash
# 终端 1
cargo run -p iam-tenant

# 终端 2
cargo run -p iam-identity

# 终端 3
cargo run -p iam-access
```

## 配置说明

### 配置文件结构

```
config/
├── shared.toml              # 所有服务共享
│   ├── [database]          # PostgreSQL 配置
│   ├── [redis]             # Redis 配置
│   ├── [jwt]               # JWT 配置
│   └── [mq.kafka]          # Kafka 配置（可选）
├── local.toml               # 本地环境
│   └── [telemetry]         # 日志级别
└── services/
    ├── iam-tenant.toml      # app_name + port
    ├── iam-identity.toml    # app_name + port
    └── iam-access.toml      # app_name + port
```

### 配置优先级

```
环境变量 > 服务配置 > 环境配置 > 共享配置
```

## 服务信息

| 服务 | gRPC | 健康检查 | 职责 | 依赖 |
|------|------|---------|------|------|
| iam-tenant | 50053 | 51053 | 租户管理 | PostgreSQL, Redis |
| iam-identity | 50051 | 51051 | 身份认证 | PostgreSQL, Redis |
| iam-access | 50052 | 51052 | 访问控制 | PostgreSQL, Redis |

## 可能的问题

### 问题 1: PostgreSQL 未启动

**解决方案**:
```bash
# 使用 Docker
docker run -d --name erp-postgres \
  -e POSTGRES_PASSWORD=postgres \
  -e POSTGRES_DB=erp \
  -p 5432:5432 \
  postgres:15-alpine

# 或使用 Docker Compose
docker-compose -f docker-compose.infrastructure.yml up -d postgres
```

### 问题 2: Redis 未启动

**解决方案**:
```bash
# 使用 Docker
docker run -d --name erp-redis \
  -p 6379:6379 \
  redis:7-alpine

# 或使用 Docker Compose
docker-compose -f docker-compose.infrastructure.yml up -d redis
```

### 问题 3: 数据库迁移未运行

**解决方案**:
```bash
./scripts/migrate-database.sh iam-tenant
./scripts/migrate-database.sh iam-identity
./scripts/migrate-database.sh iam-access
```

### 问题 4: 端口被占用

**解决方案**:
```bash
# 查看占用进程
lsof -i :50051

# 停止服务
./scripts/stop-iam-services.sh
```

## 验证清单

启动后验证：

- [ ] PostgreSQL 连接成功
- [ ] Redis 连接成功
- [ ] 三个服务进程都在运行
- [ ] gRPC 端口可访问（50051-50053）
- [ ] 健康检查端点返回正常（51051-51053）
- [ ] 日志没有错误信息

### 验证命令

```bash
# 检查进程
ps aux | grep iam-

# 检查端口
lsof -i :50051
lsof -i :50052
lsof -i :50053

# 检查健康状态
curl http://localhost:51051/health
curl http://localhost:51052/health
curl http://localhost:51053/health

# 查看日志
tail -f logs/iam-identity.log
```

## 快速参考

### 启动
```bash
# 完整启动
docker-compose -f docker-compose.infrastructure.yml up -d
./scripts/start-iam-services.sh

# 快速启动（基础设施已就绪）
./scripts/start-iam-services.sh
```

### 停止
```bash
# 停止服务
./scripts/stop-iam-services.sh

# 停止基础设施
docker-compose -f docker-compose.infrastructure.yml down
```

### 检查
```bash
# 检查准备情况
./scripts/check-iam-readiness.sh

# 检查健康状态
curl http://localhost:51051/health
```

### 查看日志
```bash
# 实时查看
tail -f logs/iam-identity.log

# 搜索错误
grep ERROR logs/iam-identity.log
```

## 文档索引

### 快速开始
- [IAM_QUICK_START.md](../IAM_QUICK_START.md) - 5 分钟快速启动
- [START_IAM_SERVICES.md](../START_IAM_SERVICES.md) - 完整启动指南

### 配置说明
- [README_CONFIG.md](../README_CONFIG.md) - 配置快速参考
- [IAM_STARTUP_TOML_ONLY.md](./IAM_STARTUP_TOML_ONLY.md) - 纯 TOML 配置

### 问题排查
- [IAM_STARTUP_ISSUES.md](./IAM_STARTUP_ISSUES.md) - 问题诊断和解决

### 技术文档
- [IAM_SERVICES_MIGRATION_COMPLETE.md](./IAM_SERVICES_MIGRATION_COMPLETE.md) - 迁移报告
- [IAM_TESTS_REVIEW.md](./IAM_TESTS_REVIEW.md) - 测试审查

## 下一步

### 1. 启动服务
```bash
# 检查准备情况
./scripts/check-iam-readiness.sh

# 启动基础设施
docker-compose -f docker-compose.infrastructure.yml up -d

# 运行迁移
./scripts/migrate-database.sh iam-tenant
./scripts/migrate-database.sh iam-identity
./scripts/migrate-database.sh iam-access

# 启动服务
./scripts/start-iam-services.sh
```

### 2. 验证服务
```bash
curl http://localhost:51051/health
curl http://localhost:51052/health
curl http://localhost:51053/health
```

### 3. 开发工作
- 测试 API 调用
- 开发新功能
- 启动其他服务

## 总结

### 优势
✅ 配置集中管理（纯 TOML）
✅ 一键启动脚本
✅ 完整的文档
✅ 问题诊断工具
✅ Docker 支持

### 特点
- 不依赖 .env 文件
- 配置优先级清晰
- 支持多环境切换
- 易于维护和扩展

### 适用场景
- 本地开发环境
- 团队协作开发
- CI/CD 集成
- 生产环境部署

IAM 服务启动方案已完成，可以开始使用！🎉
