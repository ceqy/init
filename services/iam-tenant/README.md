# IAM-Tenant 服务

SaaS 多租户管理微服务，提供完整的租户生命周期管理、订阅管理、配额控制和特性开关。

## ✨ 特性

- ✅ 租户生命周期管理（创建、激活、暂停、删除）
- ✅ 订阅管理（计划升级/降级）
- ✅ 配额管理（使用量跟踪和限制）
- ✅ 特性开关（动态功能控制）
- ✅ 多租户隔离（Shared/Dedicated/Hybrid）
- ✅ 完整的 gRPC API（28 个方法）
- ✅ DDD + CQRS 架构
- ✅ 事件驱动（32 个领域事件）

## 🚀 快速开始

```bash
# 一键启动
cargo run --release --manifest-path services/iam-tenant/Cargo.toml
```

就这么简单！`bootstrap` 会自动处理：
- ✅ 配置加载（cuba-config + Vault）
- ✅ 数据库连接（PostgreSQL）
- ✅ Redis 连接
- ✅ 健康检查服务器
- ✅ Metrics 采集

详见：[QUICK_START.md](./QUICK_START.md)

## 📊 服务端口

- **gRPC**: 50053
- **健康检查**: 51053 (HTTP)

## 🔧 配置

项目使用 `cuba-config` 统一管理配置，支持：
- 环境变量（开发环境）
- Vault（生产环境）

无需本地配置文件！

## 📖 文档

- [QUICK_START.md](./QUICK_START.md) - 快速开始
- [DEPLOYMENT_GUIDE.md](./DEPLOYMENT_GUIDE.md) - 完整部署指南
- [INTEGRATION_COMPLETE.md](./INTEGRATION_COMPLETE.md) - 集成报告
- [FINAL_COMPLETION_REPORT.md](./FINAL_COMPLETION_REPORT.md) - 实现报告

## 🏗️ 架构

```
services/iam-tenant/
├── src/
│   ├── domain/          # 领域层（实体、事件、仓储接口）
│   ├── application/     # 应用层（命令、查询、处理器）
│   ├── infrastructure/  # 基础设施层（PostgreSQL 实现）
│   └── api/             # API 层（gRPC 服务）
├── migrations/          # 数据库迁移
└── proto/               # Protobuf 定义
```

## 🎯 核心功能

### 租户管理
- CreateTenant, GetTenant, UpdateTenant, DeleteTenant, ListTenants

### 生命周期
- ActivateTenant, SuspendTenant, StartTrial

### 订阅管理
- CreateSubscription, UpgradeSubscription, DowngradeSubscription

### 配额管理
- CheckQuota, UpdateQuota, GetQuota, ListQuotas

### 特性开关
- CheckFeatureEnabled, ToggleFeature, GetFeatureFlag

### 租户配置
- GetConfig, UpdateConfig

### 跨服务集成
- GetTenantStatus, BatchGetTenantStatus

## 🔗 API 定义

完整的 gRPC API 定义：[proto/iam/tenant.proto](../../proto/iam/tenant.proto)

## 📝 License

MIT
