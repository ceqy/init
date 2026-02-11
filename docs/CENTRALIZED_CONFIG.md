# 集中配置管理方案

## 问题

40+ 微服务，配置分散在各处：
- ❌ 配置重复（数据库地址重复 40+ 次）
- ❌ 修改困难（改一个配置要改 40+ 个文件）
- ❌ 容易出错（某个服务忘记改）
- ❌ 维护成本高

---

## 解决方案：三层配置

```
1. 共享配置（shared.toml）      → 所有服务通用
2. 环境配置（local/development.toml） → 环境特定
3. 服务配置（services/*.toml）   → 服务特定（可选）
```

### 配置优先级

```
环境变量 > 服务配置 > 环境配置 > 共享配置
```

---

## 目录结构

```
config/
├── shared.toml              # 共享配置（所有服务）
├── local.toml               # 本地开发环境
├── development.toml         # 开发服务器环境
├── staging.toml             # 测试环境
├── production.toml          # 生产环境
└── services/                # 服务特定配置
    ├── iam-identity.toml    # 只包含 app_name 和 port
    ├── iam-tenant.toml
    ├── iam-access.toml
    └── mdm-material.toml
```

---

## 配置文件内容

### 1. shared.toml（共享配置）

```toml
# 所有服务共享的配置
# 修改一次，所有服务生效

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
secret = "dev-jwt-secret"
expires_in = 3600
refresh_expires_in = 604800

[telemetry]
log_level = "debug"

[mq.kafka]
bootstrap_servers = "localhost:9092"
```

### 2. development.toml（开发服务器）

```toml
# 开发服务器环境配置
# 覆盖 shared.toml 中的配置

app_env = "development"

[database]
url = "postgres://postgres:postgres@10.0.0.10:5432/erp"
max_connections = 5

[redis]
url = "redis://10.0.0.10:6379"

[etcd]
url = "http://10.0.0.10:2379"
host = "10.0.0.10"
port = 2379
```

### 3. services/iam-identity.toml（服务特定）

```toml
# 只包含服务特定的配置

app_name = "iam-identity"

[server]
host = "0.0.0.0"
port = 50051
```

---

## 配置加载逻辑

### 修改 crates/config/src/lib.rs

```rust
async fn load_from_files(service_name: &str) -> Result<Self, ConfigError> {
    let app_env = std::env::var("APP_ENV").unwrap_or_else(|_| "local".to_string());
    let project_root = find_project_root()?;

    // 配置加载顺序（后面的覆盖前面的）
    let figment = Figment::new()
        // 1. 共享配置
        .merge(Toml::file(format!("{}/config/shared.toml", project_root)))
        
        // 2. 环境配置
        .merge(Toml::file(format!("{}/config/{}.toml", project_root, app_env)))
        
        // 3. 服务特定配置
        .merge(Toml::file(format!("{}/config/services/{}.toml", project_root, service_name)))
        
        // 4. 环境变量（最高优先级）
        .merge(Env::prefixed("APP_").split("_"));

    let config: Self = figment.extract().map_err(Box::new)?;
    eprintln!("✅ Config loaded: {} (env: {})", service_name, app_env);
    Ok(config)
}

// 查找项目根目录
fn find_project_root() -> Result<String, ConfigError> {
    let mut current = std::env::current_dir()?;
    
    loop {
        if current.join("Cargo.toml").exists() && current.join("config").exists() {
            return Ok(current.to_string_lossy().to_string());
        }
        
        if !current.pop() {
            return Err(ConfigError::Custom("Project root not found".to_string()));
        }
    }
}
```

---

## 使用方式

### 本地开发

```bash
# 使用 shared.toml + local.toml
cargo run -p iam-identity

# 配置来源：
# 1. config/shared.toml
# 2. config/local.toml
# 3. config/services/iam-identity.toml
```

### 连接开发服务器

```bash
# 使用 shared.toml + development.toml
APP_ENV=development cargo run -p iam-identity

# 配置来源：
# 1. config/shared.toml
# 2. config/development.toml
# 3. config/services/iam-identity.toml
```

### 临时覆盖

```bash
# 临时修改数据库地址
APP_DATABASE_URL=postgres://test:5432/test \
  cargo run -p iam-identity
```

---

## 优点

### ✅ 集中管理

```toml
# 修改一次，所有服务生效
# config/shared.toml
[database]
url = "postgres://new-server:5432/erp"  # 改一次

# 40+ 个服务自动使用新配置
```

### ✅ 环境隔离

```bash
# 本地开发
cargo run -p pm-po
# 使用 local.toml

# 开发服务器
APP_ENV=development cargo run -p pm-po
# 使用 development.toml
```

### ✅ 服务特定配置

```toml
# config/services/iam-identity.toml
# 只包含服务特定的配置

app_name = "iam-identity"

[server]
port = 50051

# 其他配置从 shared.toml 继承
```

### ✅ 易于维护

```
修改数据库地址：
  旧方案：修改 40+ 个文件
  新方案：修改 1 个文件（config/shared.toml）
```

---

## 生成服务配置脚本

```bash
#!/bin/bash
# scripts/gen-service-config.sh

SERVICE_NAME=$1
SERVICE_PORT=$2

if [ -z "$SERVICE_NAME" ] || [ -z "$SERVICE_PORT" ]; then
    echo "Usage: $0 <service-name> <port>"
    echo "Example: $0 iam-identity 50051"
    exit 1
fi

mkdir -p config/services

cat > "config/services/$SERVICE_NAME.toml" << EOF
# $SERVICE_NAME 服务配置
# 只包含服务特定的配置，其他配置从 shared.toml 继承

app_name = "$SERVICE_NAME"

[server]
host = "0.0.0.0"
port = $SERVICE_PORT
EOF

echo "✅ 配置文件已生成: config/services/$SERVICE_NAME.toml"
```

**使用：**
```bash
./scripts/gen-service-config.sh iam-identity 50051
./scripts/gen-service-config.sh iam-tenant 50053
./scripts/gen-service-config.sh mdm-material 50151
```

---

## 批量生成所有服务配置

```bash
#!/bin/bash
# scripts/gen-all-service-configs.sh

# 服务列表（服务名:端口）
SERVICES=(
    "iam-identity:50051"
    "iam-access:50052"
    "iam-tenant:50053"
    "mdm-material:50151"
    "mdm-bp:50152"
    "fi-gl:50201"
    "fi-ap:50202"
    "fi-ar:50203"
    # ... 添加所有服务
)

mkdir -p config/services

for service_config in "${SERVICES[@]}"; do
    IFS=':' read -r service port <<< "$service_config"
    
    cat > "config/services/$service.toml" << EOF
# $service 服务配置

app_name = "$service"

[server]
host = "0.0.0.0"
port = $port
EOF
    
    echo "✅ $service"
done

echo ""
echo "🎉 所有服务配置已生成！"
```

---

## 迁移步骤

### 1. 创建集中配置

```bash
# 创建目录
mkdir -p config/services

# 创建共享配置
cat > config/shared.toml << 'EOF'
[database]
url = "postgres://postgres:postgres@localhost:5432/erp"
max_connections = 10

[redis]
url = "redis://localhost:6379"

[etcd]
url = "http://localhost:2379"
EOF

# 创建环境配置
cat > config/local.toml << 'EOF'
app_env = "local"
EOF

cat > config/development.toml << 'EOF'
app_env = "development"

[database]
url = "postgres://postgres:postgres@10.0.0.10:5432/erp"
EOF
```

### 2. 生成服务配置

```bash
./scripts/gen-all-service-configs.sh
```

### 3. 修改配置加载逻辑

修改 `crates/config/src/lib.rs`（见上面的代码）

### 4. 测试

```bash
# 测试本地开发
cargo run -p iam-identity

# 测试开发服务器
APP_ENV=development cargo run -p iam-identity
```

### 5. 删除旧配置（可选）

```bash
# 备份旧配置
mkdir -p backup/old-configs
cp -r services/*/config backup/old-configs/

# 删除旧配置
find services -name "config" -type d -exec rm -rf {} +
```

---

## 总结

### 对比

| 方案 | 配置文件数量 | 修改数据库地址 | 维护成本 |
|------|------------|--------------|---------|
| 旧方案 | 40+ 个 | 修改 40+ 个文件 | 高 |
| 新方案 | 1 个共享 + 40 个服务 | 修改 1 个文件 | 低 |

### 核心优势

1. ✅ **集中管理** - 共享配置修改一次，所有服务生效
2. ✅ **环境隔离** - 不同环境使用不同配置文件
3. ✅ **服务特定** - 每个服务只配置特殊的部分
4. ✅ **易于维护** - 配置清晰，修改简单

### 一句话

**共享配置集中管理，服务配置按需覆盖。**
