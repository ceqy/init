# 简化的配置方案

## 核心原则

**配置文件为主，环境变量为辅。**

---

## 配置文件结构

```
services/<服务名>/config/
├── default.toml          # 本地开发（localhost）
├── development.toml      # 开发服务器（共享）
├── staging.toml          # 测试环境（可选）
└── production.toml       # 生产环境（可选）
```

---

## 使用方式

### 本地开发（默认）

```bash
# 使用 default.toml
cargo run -p pm-po
```

**配置内容：**
```toml
# services/pm-po/config/default.toml

app_name = "pm-po"
app_env = "local"

[database]
url = "postgres://postgres:postgres@localhost:5432/erp"

[redis]
url = "redis://localhost:6379"

[server]
host = "127.0.0.1"
port = 50301
```

---

### 连接开发服务器

```bash
# 使用 development.toml
APP_ENV=development cargo run -p pm-po
```

**配置内容：**
```toml
# services/pm-po/config/development.toml

app_name = "pm-po"
app_env = "development"

[database]
url = "postgres://postgres:postgres@10.0.0.10:5432/erp"

[redis]
url = "redis://10.0.0.10:6379"

[etcd]
url = "http://10.0.0.10:2379"

[server]
host = "0.0.0.0"  # 允许外部访问
port = 50301
```

---

### 临时覆盖（可选）

```bash
# 临时使用不同的数据库
APP_DATABASE_URL=postgres://other-server:5432/test \
  cargo run -p pm-po

# 临时使用不同的端口
APP_SERVER_PORT=60000 cargo run -p pm-po
```

---

## 配置优先级

```
环境变量 > {APP_ENV}.toml > default.toml
```

**示例：**
```toml
# default.toml
[server]
port = 50301

# development.toml
[server]
port = 50301

# 环境变量
APP_SERVER_PORT=60000

# 实际使用：60000
```

---

## 不需要 .env 文件

### 为什么不需要？

1. **配置文件已经足够**
   - `default.toml` 用于本地开发
   - `development.toml` 用于开发服务器
   - 不需要额外的 `.env` 文件

2. **环境变量用于临时覆盖**
   - 只在需要时使用
   - 不需要持久化到文件

3. **避免配置重复**
   - 配置文件和 `.env` 内容重复
   - 维护成本高

---

## 推荐的开发流程

### 1. 本地开发（全部本地）

```bash
# 启动本地基础设施
docker-compose up -d postgres redis etcd

# 运行服务（使用 default.toml）
cargo run -p pm-po
```

### 2. 混合开发（连接开发服务器）

```bash
# 方式 1：设置环境变量
export APP_ENV=development
cargo run -p pm-po

# 方式 2：直接指定
APP_ENV=development cargo run -p pm-po

# 方式 3：创建启动脚本
cat > run-dev.sh << 'EOF'
#!/bin/bash
APP_ENV=development cargo run -p "$@"
EOF

chmod +x run-dev.sh
./run-dev.sh pm-po
```

### 3. 团队协作

```bash
# 团队成员 A：开发采购模块
APP_ENV=development cargo run -p pm-po

# 团队成员 B：开发财务模块
APP_ENV=development cargo run -p fi-gl

# 都连接到同一个开发服务器
# 共享 IAM、MDM 等基础服务
```

---

## 配置文件模板

### default.toml（本地开发）

```toml
app_name = "{service_name}"
app_env = "local"

[database]
url = "postgres://postgres:postgres@localhost:5432/erp"
max_connections = 10

[redis]
url = "redis://localhost:6379"

[etcd]
url = "http://localhost:2379"
host = "localhost"
port = 2379

[jwt]
secret = "dev-jwt-secret-change-in-production"
expires_in = 3600
refresh_expires_in = 604800

[server]
host = "127.0.0.1"
port = {service_port}

[telemetry]
log_level = "debug"

[mq.kafka]
bootstrap_servers = "localhost:9092"
host = "localhost"
port = 9092
```

### development.toml（开发服务器）

```toml
app_name = "{service_name}"
app_env = "development"

[database]
url = "postgres://postgres:postgres@10.0.0.10:5432/erp"
max_connections = 5  # 减少连接数

[redis]
url = "redis://10.0.0.10:6379"

[etcd]
url = "http://10.0.0.10:2379"
host = "10.0.0.10"
port = 2379

[jwt]
secret = "dev-jwt-secret-change-in-production"
expires_in = 3600
refresh_expires_in = 604800

[server]
host = "0.0.0.0"  # 允许外部访问
port = {service_port}

[telemetry]
log_level = "debug"

[mq.kafka]
bootstrap_servers = "10.0.0.10:9092"
host = "10.0.0.10"
port = 9092
```

---

## 生成配置文件脚本

```bash
#!/bin/bash
# scripts/gen-config.sh

SERVICE_NAME=$1
SERVICE_PORT=$2
DEV_SERVER=${3:-"10.0.0.10"}

if [ -z "$SERVICE_NAME" ] || [ -z "$SERVICE_PORT" ]; then
    echo "Usage: $0 <service-name> <port> [dev-server-ip]"
    echo "Example: $0 pm-po 50301 10.0.0.10"
    exit 1
fi

CONFIG_DIR="services/$SERVICE_NAME/config"
mkdir -p "$CONFIG_DIR"

# 生成 default.toml
cat > "$CONFIG_DIR/default.toml" << EOF
app_name = "$SERVICE_NAME"
app_env = "local"

[database]
url = "postgres://postgres:postgres@localhost:5432/erp"
max_connections = 10

[redis]
url = "redis://localhost:6379"

[etcd]
url = "http://localhost:2379"
host = "localhost"
port = 2379

[jwt]
secret = "dev-jwt-secret-change-in-production"
expires_in = 3600
refresh_expires_in = 604800

[server]
host = "127.0.0.1"
port = $SERVICE_PORT

[telemetry]
log_level = "debug"

[mq.kafka]
bootstrap_servers = "localhost:9092"
host = "localhost"
port = 9092
EOF

# 生成 development.toml
cat > "$CONFIG_DIR/development.toml" << EOF
app_name = "$SERVICE_NAME"
app_env = "development"

[database]
url = "postgres://postgres:postgres@$DEV_SERVER:5432/erp"
max_connections = 5

[redis]
url = "redis://$DEV_SERVER:6379"

[etcd]
url = "http://$DEV_SERVER:2379"
host = "$DEV_SERVER"
port = 2379

[jwt]
secret = "dev-jwt-secret-change-in-production"
expires_in = 3600
refresh_expires_in = 604800

[server]
host = "0.0.0.0"
port = $SERVICE_PORT

[telemetry]
log_level = "debug"

[mq.kafka]
bootstrap_servers = "$DEV_SERVER:9092"
host = "$DEV_SERVER"
port = 9092
EOF

echo "✅ 配置文件已生成:"
echo "   - $CONFIG_DIR/default.toml"
echo "   - $CONFIG_DIR/development.toml"
```

**使用：**
```bash
./scripts/gen-config.sh pm-po 50301 10.0.0.10
```

---

## 总结

### 配置文件的作用

| 文件 | 用途 | 何时使用 |
|------|------|---------|
| `default.toml` | 本地开发 | 默认（不设置 APP_ENV） |
| `development.toml` | 开发服务器 | `APP_ENV=development` |
| `staging.toml` | 测试环境 | `APP_ENV=staging` |
| `production.toml` | 生产环境 | `APP_ENV=production` |

### 环境变量的作用

| 变量 | 用途 | 何时使用 |
|------|------|---------|
| `APP_ENV` | 选择配置文件 | 切换环境 |
| `APP_*` | 覆盖配置项 | 临时测试 |

### 不需要 .env 文件

- ❌ 配置重复
- ❌ 维护成本高
- ✅ 配置文件已经足够
- ✅ 环境变量用于临时覆盖

### 推荐做法

```bash
# 本地开发
cargo run -p pm-po

# 连接开发服务器
APP_ENV=development cargo run -p pm-po

# 临时覆盖（可选）
APP_DATABASE_URL=postgres://test:5432/test cargo run -p pm-po
```

**一句话：用配置文件管理环境，用环境变量临时覆盖。**
