# IAM 服务启动指南（无 Docker）

## 📋 需要的基础设施

IAM 服务需要以下基础设施支持：

### 1. PostgreSQL 数据库
- **版本**: PostgreSQL 12+
- **默认连接**: `postgres://postgres:postgres@localhost:5432/erp`
- **需要的数据库**: `erp`

### 2. Redis 缓存
- **版本**: Redis 5+
- **默认连接**: `redis://localhost:6379`
- **密码**: 无

### 3. Kafka 消息队列（可选）
- **版本**: Kafka 2.8+
- **默认连接**: `localhost:9092`
- **说明**: 可选，不影响服务启动

## 🔧 配置连接信息

### 当前配置（config/shared.toml）

```toml
[database]
url = "postgres://postgres:postgres@localhost:5432/erp"
max_connections = 10

[redis]
url = "redis://localhost:6379"

[mq.kafka]
bootstrap_servers = "localhost:9092"
```

### 如何修改连接信息

编辑 `config/shared.toml` 文件：

```bash
vim config/shared.toml
```

修改为你的实际连接信息：

```toml
[database]
# 格式: postgres://用户名:密码@主机:端口/数据库名
url = "postgres://your_user:your_password@your_host:5432/erp"
max_connections = 10

[redis]
# 格式: redis://主机:端口
# 如果有密码: redis://:password@host:port
url = "redis://your_host:6379"

[mq.kafka]
# 格式: 主机:端口
bootstrap_servers = "your_host:9092"
```

## 🚀 启动步骤

### 步骤 1: 准备基础设施

**请确保以下服务已启动并可连接**：

1. PostgreSQL 服务已启动
2. Redis 服务已启动
3. 数据库 `erp` 已创建

### 步骤 2: 检查准备情况

```bash
./scripts/check-iam-readiness.sh
```

这个脚本会检查：
- ✅ 配置文件是否存在
- ✅ 服务是否编译通过
- ✅ 端口是否空闲
- ⚠️ 提醒你确认基础设施

### 步骤 3: 创建数据库（如果还没有）

如果你的 PostgreSQL 中还没有 `erp` 数据库，需要先创建：

```sql
-- 连接到 PostgreSQL
-- 然后执行：
CREATE DATABASE erp;
```

### 步骤 4: 运行数据库迁移

```bash
# 为每个 IAM 服务运行迁移
./scripts/migrate-database.sh iam-tenant
./scripts/migrate-database.sh iam-identity
./scripts/migrate-database.sh iam-access
```

### 步骤 5: 启动服务

#### 方式 A: 使用启动脚本（推荐）

```bash
./scripts/start-iam-services.sh
```

服务会在后台运行，日志保存在 `logs/` 目录。

#### 方式 B: 手动启动（开发调试）

在三个不同的终端中分别运行：

```bash
# 终端 1
cargo run -p iam-tenant

# 终端 2
cargo run -p iam-identity

# 终端 3
cargo run -p iam-access
```

### 步骤 6: 验证服务

```bash
# 检查健康状态
curl http://localhost:51051/health  # iam-identity
curl http://localhost:51052/health  # iam-access
curl http://localhost:51053/health  # iam-tenant

# 预期输出
{"status":"healthy"}
```

## 📊 服务信息

| 服务 | gRPC 端口 | 健康检查端口 | 日志文件 |
|------|----------|-------------|---------|
| iam-tenant | 50053 | 51053 | logs/iam-tenant.log |
| iam-identity | 50051 | 51051 | logs/iam-identity.log |
| iam-access | 50052 | 51052 | logs/iam-access.log |

## 🛑 停止服务

```bash
# 使用停止脚本
./scripts/stop-iam-services.sh

# 或手动停止
pkill iam-tenant
pkill iam-identity
pkill iam-access
```

## 🔍 故障排查

### 问题 1: 数据库连接失败

**错误信息**:
```
Error: Failed to connect to database
connection refused
```

**解决方案**:
1. 确认 PostgreSQL 服务已启动
2. 确认连接信息正确（主机、端口、用户名、密码）
3. 确认数据库 `erp` 已创建
4. 检查防火墙设置

**修改配置**:
```bash
vim config/shared.toml

# 修改为你的实际连接信息
[database]
url = "postgres://your_user:your_password@your_host:5432/erp"
```

### 问题 2: Redis 连接失败

**错误信息**:
```
Error: Failed to connect to Redis
Connection refused
```

**解决方案**:
1. 确认 Redis 服务已启动
2. 确认连接信息正确（主机、端口）
3. 如果 Redis 有密码，需要在 URL 中包含密码

**修改配置**:
```bash
vim config/shared.toml

# 无密码
[redis]
url = "redis://your_host:6379"

# 有密码
[redis]
url = "redis://:your_password@your_host:6379"
```

### 问题 3: 数据库迁移失败

**错误信息**:
```
Error: relation "users" does not exist
```

**解决方案**:
```bash
# 重新运行迁移
./scripts/migrate-database.sh iam-identity

# 或手动运行
cd services/iam-identity
sqlx migrate run --database-url "postgres://user:pass@host:5432/erp"
```

### 问题 4: 端口被占用

**错误信息**:
```
Error: Address already in use
```

**解决方案**:
```bash
# 查看占用进程
lsof -i :50051

# 停止服务
./scripts/stop-iam-services.sh

# 或杀死进程
kill -9 <PID>
```

## 📝 查看日志

```bash
# 实时查看日志
tail -f logs/iam-identity.log

# 查看所有服务日志
tail -f logs/iam-*.log

# 搜索错误
grep ERROR logs/iam-identity.log
```

## 🔄 重启服务

```bash
# 停止服务
./scripts/stop-iam-services.sh

# 启动服务
./scripts/start-iam-services.sh
```

## 💡 开发工作流

```bash
# 1. 修改代码
vim services/iam-identity/src/main.rs

# 2. 停止服务（如果在运行）
./scripts/stop-iam-services.sh

# 3. 重新启动
cargo run -p iam-identity

# 或使用启动脚本
./scripts/start-iam-services.sh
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

## 📚 相关文档

- [README_CONFIG.md](README_CONFIG.md) - 配置说明
- [docs/IAM_STARTUP_ISSUES.md](docs/IAM_STARTUP_ISSUES.md) - 问题诊断

## 🎯 下一步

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

祝开发愉快！🚀
