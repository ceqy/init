# IAM 服务启动问题诊断

## 检查结果总结

### ✅ 已就绪
- 配置文件完整（shared.toml, local.toml, 服务配置）
- 所有服务编译通过
- 端口 50051-50053 空闲
- 数据库迁移文件完整

### ⚠️ 需要确认
- PostgreSQL 是否已启动并可连接
- Redis 是否已启动并可连接
- 数据库 'erp' 是否已创建
- 数据库迁移是否已运行

## 可能遇到的问题

### 问题 1: PostgreSQL 未启动或连接失败

**错误信息**:
```
Error: Failed to connect to database
connection refused
```

**解决方案**:

#### 方案 A: 使用 Docker 启动 PostgreSQL
```bash
# 启动 PostgreSQL
docker run -d \
  --name postgres-erp \
  -e POSTGRES_PASSWORD=postgres \
  -e POSTGRES_DB=erp \
  -p 5432:5432 \
  postgres:15

# 验证连接
docker exec -it postgres-erp psql -U postgres -d erp -c "SELECT 1;"
```

#### 方案 B: 使用本地 PostgreSQL
```bash
# macOS (使用 Homebrew)
brew install postgresql@15
brew services start postgresql@15

# 创建数据库
createdb erp

# 或使用 psql
psql -U postgres -c "CREATE DATABASE erp;"
```

#### 方案 C: 修改配置连接到远程数据库
```bash
# 编辑 config/shared.toml
vim config/shared.toml

# 修改数据库 URL
[database]
url = "postgres://user:password@remote-host:5432/erp"
```

### 问题 2: Redis 未启动或连接失败

**错误信息**:
```
Error: Failed to connect to Redis
Connection refused
```

**解决方案**:

#### 方案 A: 使用 Docker 启动 Redis
```bash
# 启动 Redis
docker run -d \
  --name redis-erp \
  -p 6379:6379 \
  redis:7

# 验证连接
docker exec -it redis-erp redis-cli ping
```

#### 方案 B: 使用本地 Redis
```bash
# macOS (使用 Homebrew)
brew install redis
brew services start redis

# 验证连接
redis-cli ping
```

#### 方案 C: 修改配置连接到远程 Redis
```bash
# 编辑 config/shared.toml
vim config/shared.toml

# 修改 Redis URL
[redis]
url = "redis://remote-host:6379"
```

### 问题 3: 数据库迁移未运行

**错误信息**:
```
Error: relation "users" does not exist
```

**解决方案**:

```bash
# 运行所有 IAM 服务的迁移
./scripts/migrate-database.sh iam-tenant
./scripts/migrate-database.sh iam-identity
./scripts/migrate-database.sh iam-access

# 或使用 sqlx-cli
cd services/iam-identity
sqlx migrate run --database-url "postgres://postgres:postgres@localhost:5432/erp"
cd ../..
```

### 问题 4: Kafka 连接失败（可选）

**错误信息**:
```
Warning: Failed to connect to Kafka
```

**说明**: Kafka 是可选的，不影响服务启动

**解决方案**:

#### 方案 A: 启动 Kafka（如果需要）
```bash
# 使用 Docker Compose
docker-compose up -d kafka zookeeper
```

#### 方案 B: 禁用 Kafka（如果不需要）
```bash
# 编辑 config/shared.toml
vim config/shared.toml

# 注释掉 Kafka 配置
# [mq.kafka]
# bootstrap_servers = "localhost:9092"
```

### 问题 5: 端口被占用

**错误信息**:
```
Error: Address already in use (os error 48)
```

**解决方案**:

```bash
# 查看占用进程
lsof -i :50051

# 杀死进程
kill -9 <PID>

# 或使用停止脚本
./scripts/stop-iam-services.sh
```

## 推荐的启动流程

### 完整启动流程（首次启动）

```bash
# 1. 检查准备情况
./scripts/check-iam-readiness.sh

# 2. 启动基础设施（如果使用 Docker）
docker run -d --name postgres-erp -e POSTGRES_PASSWORD=postgres -e POSTGRES_DB=erp -p 5432:5432 postgres:15
docker run -d --name redis-erp -p 6379:6379 redis:7

# 3. 等待基础设施就绪
sleep 5

# 4. 运行数据库迁移
./scripts/migrate-database.sh iam-tenant
./scripts/migrate-database.sh iam-identity
./scripts/migrate-database.sh iam-access

# 5. 启动服务
./scripts/start-iam-services.sh

# 6. 验证服务
curl http://localhost:51051/health
curl http://localhost:51052/health
curl http://localhost:51053/health
```

### 简化启动流程（基础设施已就绪）

```bash
# 1. 检查准备情况
./scripts/check-iam-readiness.sh

# 2. 启动服务
./scripts/start-iam-services.sh
```

### 开发调试流程（手动启动）

```bash
# 终端 1: 启动 iam-tenant
cargo run -p iam-tenant

# 终端 2: 启动 iam-identity
cargo run -p iam-identity

# 终端 3: 启动 iam-access
cargo run -p iam-access
```

## 验证服务状态

### 检查进程
```bash
# 查看运行的服务
ps aux | grep iam-

# 查看端口监听
lsof -i :50051
lsof -i :50052
lsof -i :50053
```

### 检查健康状态
```bash
# iam-identity
curl http://localhost:51051/health
curl http://localhost:51051/ready

# iam-access
curl http://localhost:51052/health
curl http://localhost:51052/ready

# iam-tenant
curl http://localhost:51053/health
curl http://localhost:51053/ready
```

### 查看日志
```bash
# 如果使用启动脚本
tail -f logs/iam-identity.log
tail -f logs/iam-access.log
tail -f logs/iam-tenant.log

# 如果手动启动，日志在终端输出
```

## 常见错误和解决方案

### 错误 1: "Failed to load configuration"

**原因**: 配置文件不存在或格式错误

**解决**:
```bash
# 检查配置文件
ls -la config/
ls -la config/services/

# 验证 TOML 格式
cargo install taplo-cli
taplo check config/shared.toml
```

### 错误 2: "Database connection pool timed out"

**原因**: PostgreSQL 连接数不足

**解决**:
```bash
# 增加连接池大小
vim config/shared.toml

[database]
max_connections = 20  # 增加连接数
```

### 错误 3: "Redis connection failed"

**原因**: Redis 未启动或配置错误

**解决**:
```bash
# 检查 Redis
redis-cli ping

# 如果失败，启动 Redis
redis-server

# 或使用 Docker
docker run -d -p 6379:6379 redis:7
```

### 错误 4: "Migration failed"

**原因**: 数据库表已存在或迁移顺序错误

**解决**:
```bash
# 查看迁移状态
psql -h localhost -U postgres -d erp -c "SELECT * FROM _migrations ORDER BY version;"

# 如果需要重置（危险！会删除所有数据）
psql -h localhost -U postgres -c "DROP DATABASE erp;"
psql -h localhost -U postgres -c "CREATE DATABASE erp;"

# 重新运行迁移
./scripts/migrate-database.sh iam-identity
```

## 使用 Docker Compose 一键启动基础设施

创建 `docker-compose.yml`:

```yaml
version: '3.8'

services:
  postgres:
    image: postgres:15
    container_name: erp-postgres
    environment:
      POSTGRES_USER: postgres
      POSTGRES_PASSWORD: postgres
      POSTGRES_DB: erp
    ports:
      - "5432:5432"
    volumes:
      - postgres-data:/var/lib/postgresql/data

  redis:
    image: redis:7
    container_name: erp-redis
    ports:
      - "6379:6379"

volumes:
  postgres-data:
```

启动命令:
```bash
# 启动基础设施
docker-compose up -d

# 停止基础设施
docker-compose down

# 停止并删除数据
docker-compose down -v
```

## 总结

### 启动前检查清单
- [ ] PostgreSQL 已启动（localhost:5432）
- [ ] Redis 已启动（localhost:6379）
- [ ] 数据库 'erp' 已创建
- [ ] 数据库迁移已运行
- [ ] 端口 50051-50053 空闲
- [ ] 配置文件完整

### 快速启动命令
```bash
# 检查准备情况
./scripts/check-iam-readiness.sh

# 启动服务
./scripts/start-iam-services.sh

# 验证服务
curl http://localhost:51051/health
```

### 获取帮助
- 查看日志: `tail -f logs/iam-identity.log`
- 检查配置: `cat config/shared.toml`
- 查看进程: `ps aux | grep iam-`
- 检查端口: `lsof -i :50051`

如果遇到其他问题，请查看服务日志获取详细错误信息。
