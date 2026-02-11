# Task 6: IAM-Tenant 服务启动成功

## 执行时间
2026-02-11

## 任务目标
启动 iam-tenant 服务并验证其正常运行

## 完成的工作

### 1. 配置文件修复
修复了 `config/shared.toml` 中的配置结构，使其符合代码期望的格式：

#### ClickHouse 配置
```toml
[clickhouse]
url = "http://10.0.0.10:8123"
database = "default"
user = "default"
password = "Srjn6H1khAvQQjaIDWVusA=="
```

#### Elasticsearch 配置
```toml
[elasticsearch]
url = "https://10.0.0.10:10008"
username = "elastic"
password = "sGlLO9lddSZW1N1TwWhhgGMRifFbjnfL"
verify_ssl = false
```

#### MinIO 配置
```toml
[minio]
endpoint = "http://10.0.0.10:10016"
console_url = "http://10.0.0.10:10015"
host = "10.0.0.10"
api_port = 10016
console_port = 10015
access_key = "admin"
secret_key = "sGlLO9lddSZW1N1TwWhhgGMRifFbjnfL"
region = "us-east-1"
```

#### RabbitMQ 配置
```toml
[mq.rabbitmq]
url = "amqp://admin:sGlLO9lddSZW1N1TwWhhgGMRifFbjnfL@10.0.0.10:5672"
management_url = "http://10.0.0.10:15672"
host = "10.0.0.10"
amqp_port = 5672
management_port = 15672
username = "admin"
password = "sGlLO9lddSZW1N1TwWhhgGMRifFbjnfL"
```

#### 监控服务配置
添加了完整的监控服务配置（Grafana, Prometheus, Alertmanager, Loki, Jaeger, Node Exporter, Promtail），每个都包含 `url` 字段。

### 2. 服务启动成功

#### 启动命令
```bash
cargo run -p iam-tenant --release --bin iam-tenant
```

#### 服务信息
- **服务名称**: iam-tenant
- **gRPC 端口**: 50053
- **健康检查端口**: 51053 (gRPC端口 + 1000)
- **状态**: ✅ 运行中

#### 健康检查验证
```bash
curl http://localhost:51053/health
# 响应: {"status":"healthy","checks":[]}
```

### 3. 基础设施连接状态

| 组件 | 状态 | 说明 |
|------|------|------|
| PostgreSQL | ✅ 已连接 | 10.0.0.10:5432/init |
| Redis | ✅ 已连接 | 10.0.0.10:6379 |
| Etcd | ✅ 已连接 | 10.0.0.10:2379，服务已注册为 Healthy |
| Jaeger OTLP | ✅ 已连接 | 10.0.0.10:4317，追踪数据正常发送 |
| Kafka | ⚠️ 连接失败 | 需要 SASL 认证配置（非阻塞） |

### 4. 服务功能状态

| 功能 | 状态 | 说明 |
|------|------|------|
| gRPC Server | ✅ 运行中 | 监听 0.0.0.0:50053 |
| 健康检查 | ✅ 正常 | HTTP 端点 /health, /ready, /metrics |
| 服务注册 | ✅ 正常 | 已在 Etcd 注册，状态 Healthy |
| Outbox 处理器 | ✅ 运行中 | 每 5 秒轮询一次 |
| 定期清理任务 | ⚠️ 部分失败 | 缺少 `plan` 列（迁移未完全应用） |
| 连接池监控 | ✅ 正常 | 每 15 秒采集一次 metrics |
| 分布式追踪 | ✅ 正常 | 数据发送到 Jaeger |

### 5. 已知问题

#### 5.1 Kafka 连接失败
**错误信息**:
```
librdkafka: Global error: BrokerTransportFailure
Disconnected: verify that security.protocol is correctly configured, 
broker might require SASL authentication
```

**原因**: Kafka 配置中的 SASL 认证未正确配置

**影响**: 不影响服务启动，事件会存储在 outbox 表中

**解决方案**: 更新 `config/shared.toml` 中的 Kafka 配置：
```toml
[mq.kafka]
bootstrap_servers = "10.0.0.10:9092"
security_protocol = "SASL_PLAINTEXT"
sasl_mechanism = "PLAIN"
sasl_username = "admin"
sasl_password = "sGlLO9lddSZW1N1TwWhhgGMRifFbjnfL"
```

#### 5.2 数据库迁移未完全应用
**错误信息**:
```
Failed to find expired subscriptions: 
error returned from database: column "plan" does not exist
```

**原因**: 迁移文件被修改导致 checksum 不匹配，部分迁移未应用

**影响**: 定期清理任务失败，不影响核心功能

**解决方案**: 
1. 手动应用 pending 的迁移
2. 或者在开发环境重建数据库

## 验证步骤

### 1. 检查服务进程
```bash
ps aux | grep iam-tenant
```

### 2. 检查健康状态
```bash
# 存活检查
curl http://localhost:51053/health

# 就绪检查
curl http://localhost:51053/ready

# Metrics
curl http://localhost:51053/metrics
```

### 3. 检查 Etcd 服务注册
```bash
etcdctl --endpoints=http://10.0.0.10:2379 get /services/iam-tenant --prefix
```

### 4. 检查日志
```bash
# 查看服务日志
tail -f /path/to/iam-tenant.log

# 或者查看 cargo run 输出
```

## 下一步

### 1. 启动 iam-identity 服务
```bash
cargo run -p iam-identity --release --bin iam-identity
```

### 2. 启动 iam-access 服务
```bash
cargo run -p iam-access --release --bin iam-access
```

### 3. 修复 Kafka 配置
更新 `config/shared.toml` 添加 SASL 认证配置

### 4. 应用数据库迁移
```bash
# 对于 iam-tenant
bash scripts/migrate-database.sh iam-tenant run

# 对于 iam-identity
bash scripts/migrate-database.sh iam-identity run

# 对于 iam-access
bash scripts/migrate-database.sh iam-access run
```

## 总结

✅ iam-tenant 服务已成功启动并运行
✅ 核心基础设施（PostgreSQL, Redis, Etcd）连接正常
✅ 健康检查和监控功能正常
✅ 服务注册和发现功能正常
⚠️ Kafka 连接需要配置 SASL 认证（非阻塞）
⚠️ 部分数据库迁移未应用（非阻塞）

服务已经可以接受 gRPC 请求，核心功能正常运行。
