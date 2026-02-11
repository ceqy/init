# 远程开发服务器配置

## 服务器信息

**服务器地址**: 10.0.0.10

## 已配置的服务

### ✅ 核心服务（必需）

#### 1. PostgreSQL 数据库
```toml
[database]
url = "postgres://postgres:PgPass16e52b03222c75c5bc539c442450bb7f@10.0.0.10:5432/init"
max_connections = 10
```

- 主机: 10.0.0.10
- 端口: 5432
- 用户名: postgres
- 数据库: init

#### 2. Redis 缓存
```toml
[redis]
url = "redis://:RedisPassa8370a073e7c4f2d91569b68dc3d8641@10.0.0.10:6379"
```

- 主机: 10.0.0.10
- 端口: 6379
- 已配置密码

#### 3. Email 服务
```toml
[email]
smtp_host = "smtp.qiye.aliyun.com"
smtp_port = 465
username = "m@eqy.cc"
from_email = "m@eqy.cc"
from_name = "init"
use_tls = true
```

- SMTP: 阿里云企业邮箱
- 端口: 465 (SSL)

### ✅ 可选服务（已配置）

#### 4. Etcd 服务发现
```toml
[etcd]
url = "http://10.0.0.10:2379"
host = "10.0.0.10"
port = 2379
username = "root"
```

#### 5. Kafka 消息队列
```toml
[mq.kafka]
bootstrap_servers = "10.0.0.10:9092"
security_protocol = "SASL_PLAINTEXT"
sasl_mechanism = "PLAIN"
username = "admin"
```

#### 6. ClickHouse 分析数据库
```toml
[clickhouse]
host = "10.0.0.10"
http_port = 8123
native_port = 9000
username = "default"
```

#### 7. Elasticsearch 搜索引擎
```toml
[elasticsearch]
host = "10.0.0.10"
port = 10008
protocol = "https"
username = "elastic"
verify_ssl = false
```

#### 8. MinIO 对象存储
```toml
[minio]
host = "10.0.0.10"
api_port = 10016
console_port = 10015
access_key = "admin"
region = "us-east-1"
```

#### 9. RabbitMQ 消息队列
```toml
[rabbitmq]
host = "10.0.0.10"
amqp_port = 5672
management_port = 15672
username = "admin"
```

#### 10. Alertmanager 告警
```toml
[alertmanager]
host = "10.0.0.10"
port = 10014
username = "admin"
```

## 配置文件位置

- **共享配置**: `config/shared.toml`
- **本地环境**: `config/local.toml`
- **服务配置**: `config/services/*.toml`

## 🚀 启动步骤

### 1. 检查配置
```bash
./scripts/check-iam-readiness.sh
```

### 2. 运行数据库迁移
```bash
# 注意：数据库名是 init，不是 erp
./scripts/migrate-database.sh iam-tenant
./scripts/migrate-database.sh iam-identity
./scripts/migrate-database.sh iam-access
```

### 3. 启动服务
```bash
./scripts/start-iam-services.sh
```

### 4. 验证服务
```bash
curl http://localhost:51051/health
curl http://localhost:51052/health
curl http://localhost:51053/health
```

## 📊 服务端口

| 服务 | gRPC 端口 | 健康检查端口 |
|------|----------|-------------|
| iam-tenant | 50053 | 51053 |
| iam-identity | 50051 | 51051 |
| iam-access | 50052 | 51052 |

## 🔍 监控端点

### Grafana
- URL: http://10.0.0.10:10010
- 用户名: admin

### Prometheus
- URL: http://10.0.0.10:10009

### Jaeger (链路追踪)
- UI: http://10.0.0.10:10011
- OTLP gRPC: 10.0.0.10:4317
- OTLP HTTP: 10.0.0.10:4318

### MinIO Console
- URL: http://10.0.0.10:10015
- Access Key: admin

### RabbitMQ Management
- URL: http://10.0.0.10:15672
- 用户名: admin

## ⚠️ 注意事项

### 1. 数据库名称
- 配置中使用的数据库名是 **init**，不是 erp
- 如果需要修改，编辑 `config/shared.toml`

### 2. 密码安全
- 配置文件包含敏感信息
- 不要提交到公共 Git 仓库
- 建议添加到 `.gitignore`

### 3. SSL/TLS
- Elasticsearch 使用 HTTPS，但 verify_ssl = false
- Email 使用 TLS (端口 465)
- 生产环境建议启用 SSL 验证

### 4. 网络连接
- 确保本地可以访问 10.0.0.10
- 检查防火墙规则
- 确认所有端口已开放

## 🔧 故障排查

### 连接失败
```bash
# 测试网络连接
ping 10.0.0.10

# 测试端口
telnet 10.0.0.10 5432  # PostgreSQL
telnet 10.0.0.10 6379  # Redis
```

### 查看日志
```bash
# 实时查看日志
tail -f logs/iam-identity.log

# 搜索错误
grep ERROR logs/iam-identity.log
```

### 数据库连接问题
```bash
# 测试 PostgreSQL 连接
psql "postgres://postgres:PgPass16e52b03222c75c5bc539c442450bb7f@10.0.0.10:5432/init" -c "SELECT 1;"
```

### Redis 连接问题
```bash
# 测试 Redis 连接
redis-cli -h 10.0.0.10 -p 6379 -a RedisPassa8370a073e7c4f2d91569b68dc3d8641 ping
```

## 📝 配置更新

如果需要修改配置：

```bash
# 编辑共享配置
vim config/shared.toml

# 编辑本地配置
vim config/local.toml

# 重启服务
./scripts/stop-iam-services.sh
./scripts/start-iam-services.sh
```

## ✅ 配置验证清单

启动前确认：

- [x] PostgreSQL 配置已更新
- [x] Redis 配置已更新
- [x] Email 配置已更新
- [x] Kafka 配置已更新
- [x] Etcd 配置已更新
- [x] ClickHouse 配置已更新
- [x] Elasticsearch 配置已更新
- [x] MinIO 配置已更新
- [x] RabbitMQ 配置已更新
- [x] Alertmanager 配置已更新
- [ ] 网络连接已测试
- [ ] 数据库迁移已运行
- [ ] 服务已启动
- [ ] 健康检查通过

## 🎯 下一步

1. **测试网络连接**
   ```bash
   ping 10.0.0.10
   ```

2. **运行检查脚本**
   ```bash
   ./scripts/check-iam-readiness.sh
   ```

3. **运行数据库迁移**
   ```bash
   ./scripts/migrate-database.sh iam-identity
   ```

4. **启动服务**
   ```bash
   ./scripts/start-iam-services.sh
   ```

5. **验证服务**
   ```bash
   curl http://localhost:51051/health
   ```

配置已完成，可以开始启动服务！🚀
