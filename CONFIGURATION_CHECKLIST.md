# IAM 服务配置清单

## 📋 必需配置（启动前必须配置）

### 1. PostgreSQL 数据库 ⭐ 必需

**配置文件**: `config/shared.toml`

```toml
[database]
url = "postgres://用户名:密码@主机:端口/数据库名"
max_connections = 10
```

**需要提供**:
- [ ] 主机地址（host）
- [ ] 端口（port，默认 5432）
- [ ] 用户名（username）
- [ ] 密码（password）
- [ ] 数据库名（database name，建议 `erp`）
- [ ] 确认数据库已创建

**示例**:
```toml
url = "postgres://postgres:mypassword@10.0.0.10:5432/erp"
```

---

### 2. Redis 缓存 ⭐ 必需

**配置文件**: `config/shared.toml`

```toml
[redis]
url = "redis://主机:端口"
# 或有密码: url = "redis://:密码@主机:端口"
```

**需要提供**:
- [ ] 主机地址（host）
- [ ] 端口（port，默认 6379）
- [ ] 密码（如果有）

**示例**:
```toml
# 无密码
url = "redis://10.0.0.10:6379"

# 有密码
url = "redis://:mypassword@10.0.0.10:6379"
```

---

### 3. JWT 密钥 ⭐ 必需

**配置文件**: `config/shared.toml`

```toml
[jwt]
secret = "你的JWT密钥-至少32个字符"
expires_in = 3600              # Token 过期时间（秒）
refresh_expires_in = 604800    # Refresh Token 过期时间（秒）
```

**需要提供**:
- [ ] JWT 密钥（至少 32 个字符，生产环境必须更改）

**生成密钥**:
```bash
# 生成随机密钥
openssl rand -base64 32
```

**示例**:
```toml
secret = "8f3d9a7b2c1e4f6a8d9b7c3e1f4a6b8c9d7e3f1a4b6c8d9e7f3a1b4c6d8e9f7"
```

---

## 📋 可选配置（根据需要配置）

### 4. Email 服务（iam-identity 需要）

**配置文件**: `config/shared.toml` 或 `services/iam-identity/config/default.toml`

```toml
[email]
smtp_host = "SMTP服务器地址"
smtp_port = 587                    # 或 465（SSL）
username = "SMTP用户名"
password = "SMTP密码"
from_email = "发件人邮箱"
from_name = "发件人名称"
use_tls = true                     # 是否使用 TLS
timeout_secs = 30
```

**用途**: 
- 用户注册验证邮件
- 密码重置邮件
- 通知邮件

**需要提供**:
- [ ] SMTP 服务器地址
- [ ] SMTP 端口
- [ ] SMTP 用户名
- [ ] SMTP 密码
- [ ] 发件人邮箱

**示例**:
```toml
[email]
smtp_host = "smtp.gmail.com"
smtp_port = 587
username = "your-email@gmail.com"
password = "your-app-password"
from_email = "noreply@yourcompany.com"
from_name = "Your Company"
use_tls = true
```

**如果暂时不需要**: 可以先使用默认配置，邮件功能会失败但不影响其他功能。

---

### 5. Kafka 消息队列（可选）

**配置文件**: `config/shared.toml`

```toml
[mq.kafka]
bootstrap_servers = "主机:端口"
host = "主机"
port = 端口
```

**用途**: 
- 事件发布
- 异步消息处理
- 服务间通信

**需要提供**:
- [ ] Kafka 服务器地址
- [ ] Kafka 端口（默认 9092）

**示例**:
```toml
[mq.kafka]
bootstrap_servers = "10.0.0.10:9092"
host = "10.0.0.10"
port = 9092
```

**如果不需要**: 可以注释掉或删除这个配置块，服务会跳过 Kafka 初始化。

---

### 6. Etcd 服务发现（可选）

**配置文件**: `config/shared.toml`

```toml
[etcd]
url = "http://主机:端口"
host = "主机"
port = 端口
```

**用途**: 
- 服务注册与发现
- 配置中心
- 分布式锁

**需要提供**:
- [ ] Etcd 服务器地址
- [ ] Etcd 端口（默认 2379）

**示例**:
```toml
[etcd]
url = "http://10.0.0.10:2379"
host = "10.0.0.10"
port = 2379
```

**如果不需要**: 可以注释掉或删除这个配置块。

---

### 7. ClickHouse 分析数据库（可选）

**用途**: 
- 日志分析
- 审计日志存储
- 大数据分析

**需要提供**:
- [ ] ClickHouse 服务器地址
- [ ] ClickHouse 端口（默认 8123）
- [ ] 用户名和密码

**如果不需要**: 服务会自动跳过 ClickHouse 初始化。

---

### 8. Elasticsearch 搜索引擎（可选）

**用途**: 
- 全文搜索
- 日志搜索
- 数据分析

**需要提供**:
- [ ] Elasticsearch 服务器地址
- [ ] Elasticsearch 端口（默认 9200）

**如果不需要**: 服务会自动跳过 Elasticsearch 初始化。

---

### 9. MinIO 对象存储（可选）

**用途**: 
- 文件存储
- 图片存储
- 附件存储

**需要提供**:
- [ ] MinIO 服务器地址
- [ ] Access Key
- [ ] Secret Key
- [ ] Bucket 名称

**如果不需要**: 服务会自动跳过 MinIO 初始化。

---

### 10. Alertmanager 告警（可选）

**用途**: 
- 系统告警
- 监控告警
- 通知推送

**需要提供**:
- [ ] Alertmanager 服务器地址
- [ ] Alertmanager 端口

**如果不需要**: 服务会自动跳过 Alertmanager 初始化。

---

## 📝 配置优先级

```
环境变量 > config/services/{service}.toml > config/local.toml > config/shared.toml
```

## 🔧 配置步骤

### 步骤 1: 配置必需服务

编辑 `config/shared.toml`:

```bash
vim config/shared.toml
```

修改以下配置：

```toml
[database]
url = "postgres://你的用户名:你的密码@你的主机:5432/erp"

[redis]
url = "redis://你的主机:6379"

[jwt]
secret = "你的JWT密钥-至少32个字符"
```

### 步骤 2: 配置可选服务（根据需要）

如果需要 Email 功能，编辑 `config/shared.toml` 添加：

```toml
[email]
smtp_host = "你的SMTP服务器"
smtp_port = 587
username = "你的SMTP用户名"
password = "你的SMTP密码"
from_email = "你的发件邮箱"
from_name = "你的发件人名称"
use_tls = true
```

### 步骤 3: 验证配置

```bash
# 检查配置文件语法
cat config/shared.toml

# 运行检查脚本
./scripts/check-iam-readiness.sh
```

### 步骤 4: 测试连接

启动服务后，查看日志确认连接成功：

```bash
tail -f logs/iam-identity.log

# 应该看到类似输出：
# [INFO] PostgreSQL pool created
# [INFO] Redis connection established
```

## 🎯 最小配置（快速开始）

如果你只想快速启动服务，只需要配置这三项：

1. **PostgreSQL** - 必需
2. **Redis** - 必需
3. **JWT Secret** - 必需

其他所有配置都是可选的，服务会自动跳过未配置的组件。

## 📋 配置模板

### 最小配置模板

```toml
# config/shared.toml

[database]
url = "postgres://postgres:postgres@localhost:5432/erp"
max_connections = 10

[redis]
url = "redis://localhost:6379"

[jwt]
secret = "change-this-to-a-secure-random-string-at-least-32-chars"
expires_in = 3600
refresh_expires_in = 604800

[telemetry]
log_level = "debug"
```

### 完整配置模板

```toml
# config/shared.toml

[database]
url = "postgres://postgres:postgres@localhost:5432/erp"
max_connections = 10

[redis]
url = "redis://localhost:6379"

[jwt]
secret = "change-this-to-a-secure-random-string-at-least-32-chars"
expires_in = 3600
refresh_expires_in = 604800

[email]
smtp_host = "smtp.gmail.com"
smtp_port = 587
username = "your-email@gmail.com"
password = "your-app-password"
from_email = "noreply@yourcompany.com"
from_name = "Your Company"
use_tls = true
timeout_secs = 30

[mq.kafka]
bootstrap_servers = "localhost:9092"
host = "localhost"
port = 9092

[etcd]
url = "http://localhost:2379"
host = "localhost"
port = 2379

[telemetry]
log_level = "debug"
otlp_endpoint = "http://localhost:4317"
```

## ✅ 配置检查清单

启动服务前，确认：

- [ ] PostgreSQL 连接信息已配置
- [ ] PostgreSQL 服务已启动
- [ ] 数据库 `erp` 已创建
- [ ] Redis 连接信息已配置
- [ ] Redis 服务已启动
- [ ] JWT 密钥已设置（生产环境必须更改）
- [ ] Email 配置已设置（如果需要邮件功能）
- [ ] 其他可选服务根据需要配置

## 🚀 下一步

配置完成后：

1. 运行检查脚本：`./scripts/check-iam-readiness.sh`
2. 运行数据库迁移：`./scripts/migrate-database.sh iam-identity`
3. 启动服务：`./scripts/start-iam-services.sh`
4. 验证服务：`curl http://localhost:51051/health`

## 📚 相关文档

- [IAM_STARTUP_NO_DOCKER.md](IAM_STARTUP_NO_DOCKER.md) - 无 Docker 启动指南
- [README_CONFIG.md](README_CONFIG.md) - 配置快速参考
- [config/shared.toml](config/shared.toml) - 共享配置文件

---

**现在请告诉我你的实际连接信息，我会帮你更新配置文件！**
