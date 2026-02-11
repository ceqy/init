# 新人上手指南 - 第一天启动所有服务

> 假设你是第一天上班的小白，这份指南帮你从零开始启动整个 ERP 系统。

---

## 前置条件检查

### 1. 开发环境

```bash
# 检查 Rust 版本
rustc --version
# 需要：1.75+

# 检查 Cargo
cargo --version

# 检查 Git
git --version
```

### 2. 基础设施服务

**必需的外部服务：**

| 服务 | 默认地址 | 用途 | 检查命令 |
|------|---------|------|---------|
| PostgreSQL | localhost:5432 | 数据库 | `psql -U postgres -c "SELECT version();"` |
| Redis | localhost:6379 | 缓存 | `redis-cli ping` |
| etcd | localhost:2379 | 服务发现 | `etcdctl version` |
| Kafka | localhost:9092 | 消息队列（可选） | `kafka-topics.sh --list --bootstrap-server localhost:9092` |
| ClickHouse | localhost:9000 | 分析数据库（可选） | `clickhouse-client --query "SELECT version()"` |

**快速启动基础设施（Docker）：**

```bash
# 如果有 docker-compose.yml
docker-compose up -d postgres redis etcd

# 或者使用项目提供的脚本
./scripts/start-infrastructure.sh
```

---

## 第一步：克隆项目并配置

### 1. 克隆代码

```bash
git clone <项目地址>
cd <项目目录>
```

### 2. 配置环境变量

```bash
# 复制环境变量模板
cp .env.local.example .env.local

# 编辑配置（重要！）
vim .env.local
```

**关键配置：**

```bash
# .env.local 内容

# ============================================================
# 禁用 Vault（开发环境不需要）
# ============================================================
# 如果你的 shell 配置了 Vault，需要禁用
# USE_VAULT=false

# ============================================================
# 数据库配置（可选覆盖）
# ============================================================
# DATABASE_URL=postgres://postgres:postgres@localhost:5432/erp

# ============================================================
# 应用环境
# ============================================================
APP_ENV=development
```

### 3. 检查 Shell 配置

```bash
# 检查是否有 Vault 配置
env | grep VAULT

# 如果有输出，需要禁用
vim ~/.zshrc  # 或 ~/.bashrc

# 注释掉这些行：
# export VAULT_ADDR=...
# export VAULT_TOKEN=...

# 重新加载
source ~/.zshrc
```

---

## 第二步：初始化数据库

### 1. 创建数据库

```bash
# 连接 PostgreSQL
psql -U postgres

# 创建数据库
CREATE DATABASE erp;

# 退出
\q
```

### 2. 运行迁移（按依赖顺序）

**核心服务（必须先启动）：**

```bash
# 1. IAM 身份服务（最基础）
./scripts/migrate-database.sh iam-identity run

# 2. IAM 租户服务
./scripts/migrate-database.sh iam-tenant run

# 3. IAM 访问控制服务
./scripts/migrate-database.sh iam-access run
```

**业务服务（可以并行）：**

```bash
# MDM 主数据管理
./scripts/migrate-database.sh mdm-material run
./scripts/migrate-database.sh mdm-bp run

# 财务模块
./scripts/migrate-database.sh fi-gl run
./scripts/migrate-database.sh fi-ap run
./scripts/migrate-database.sh fi-ar run

# 采购模块
./scripts/migrate-database.sh pm-po run
./scripts/migrate-database.sh pm-iv run

# 制造模块
./scripts/migrate-database.sh mf-om run
./scripts/migrate-database.sh mf-pp run

# ... 其他服务
```

**批量迁移脚本：**

```bash
# 创建批量迁移脚本
cat > migrate-all.sh << 'EOF'
#!/bin/bash
set -e

SERVICES=(
    # 核心服务（按顺序）
    "iam-identity"
    "iam-tenant"
    "iam-access"
    
    # MDM 服务
    "mdm-material"
    "mdm-bp"
    
    # 财务服务
    "fi-gl"
    "fi-ap"
    "fi-ar"
    "fi-co"
    "fi-coa"
    "fi-tr"
    
    # 采购服务
    "pm-po"
    "pm-iv"
    "pm-sa"
    "pm-se"
    "pm-vs"
    "pm-ct"
    
    # 制造服务
    "mf-om"
    "mf-pp"
    "mf-qi"
    "mf-sf"
    "mf-kb"
    "mf-eng"
    
    # 供应链服务
    "sc-im"
    "sc-wm"
    "sc-tp"
    "sc-df"
    "sc-bt"
    "sc-vs"
    
    # 销售服务
    "sd-so"
    "sd-pe"
    "sd-rr"
    "sd-an"
    
    # 资产管理
    "am-ah"
    "am-eh"
    "am-gs"
    "am-pm"
    
    # 客户服务
    "cs-cb"
    "cs-fd"
    "cs-wc"
    
    # 人力资源
    "hr-ex"
    "hr-ta"
    
    # 研发
    "rd-pl"
    "rd-ps"
    
    # 组织
    "org-enterprise"
)

echo "🚀 Starting database migrations for all services..."
echo ""

for service in "${SERVICES[@]}"; do
    if [ -d "services/$service" ]; then
        echo "📊 Migrating: $service"
        ./scripts/migrate-database.sh "$service" run || echo "⚠️  $service migration failed (may not have migrations)"
        echo ""
    else
        echo "⚠️  Service not found: $service"
    fi
done

echo "✅ All migrations completed!"
EOF

chmod +x migrate-all.sh

# 运行批量迁移
./migrate-all.sh
```

---

## 第三步：服务启动顺序

### 启动顺序说明

**依赖关系：**

```
1. 基础设施（PostgreSQL, Redis, etcd）
   ↓
2. IAM 核心服务（租户 → 身份 → 访问控制）
   ↓
3. 网关服务（API Gateway）
   ↓
4. 业务服务（可以并行启动）
```

### 1. 启动 IAM 核心服务

> 📖 **详细指南**: 参考 [IAM 服务启动指南](IAM_SERVICES_STARTUP_GUIDE.md) 了解完整的启动流程、依赖关系和故障排查。

**推荐启动顺序（业务逻辑）：**

**终端 1：IAM Tenant（租户服务）- 最先启动**
```bash
cargo run -p iam-tenant

# 等待看到：
# ✅ gRPC server starting addr=0.0.0.0:50053
# 健康检查: curl http://localhost:51053/health
```

**为什么最先？** 租户是多租户系统的基础，用户和权限都属于某个租户。

**终端 2：IAM Identity（身份服务）- 其次启动**
```bash
cargo run -p iam-identity

# 等待看到：
# ✅ gRPC server starting addr=0.0.0.0:50051
# 健康检查: curl http://localhost:51051/health
```

**为什么其次？** 用户身份认证依赖租户，提供 JWT Token 生成和验证。

**终端 3：IAM Access（访问控制服务）- 最后启动**
```bash
cargo run -p iam-access

# 等待看到：
# ✅ gRPC server starting addr=0.0.0.0:50052
# 健康检查: curl http://localhost:51052/health
```

**为什么最后？** 权限控制基于已认证的用户，提供 RBAC 和策略管理。

> 💡 **提示**: 虽然三个服务技术上可以并行启动（无相互依赖），但按业务逻辑顺序启动更符合系统架构。

### 2. 启动网关服务（可选）

**终端 4：Gateway**
```bash
cargo run -p gateway

# 等待看到：
# ✅ Gateway server starting addr=0.0.0.0:8080
```

### 3. 启动业务服务（按需启动）

**MDM 服务：**
```bash
# 终端 5
cargo run -p mdm-material  # 物料主数据

# 终端 6
cargo run -p mdm-bp        # 业务伙伴主数据
```

**财务服务：**
```bash
# 终端 7
cargo run -p fi-gl         # 总账

# 终端 8
cargo run -p fi-ap         # 应付账款

# 终端 9
cargo run -p fi-ar         # 应收账款
```

**采购服务：**
```bash
# 终端 10
cargo run -p pm-po         # 采购订单

# 终端 11
cargo run -p pm-iv         # 发票验证
```

**... 其他服务按需启动**

---

## 第四步：验证服务状态

### 1. 检查服务健康状态

每个服务启动后，会在 **gRPC 端口 + 1000** 提供健康检查：

```bash
# IAM Identity (50051 + 1000 = 51051)
curl http://localhost:51051/health
# 响应：{"status":"healthy"}

# IAM Tenant (50053 + 1000 = 51053)
curl http://localhost:51053/health

# IAM Access (50052 + 1000 = 51052)
curl http://localhost:51052/health

# MDM Material (50151 + 1000 = 51151)
curl http://localhost:51151/health
```

### 2. 检查服务注册（etcd）

```bash
# 查看已注册的服务
etcdctl get --prefix /services/

# 查看特定服务
etcdctl get --prefix /services/iam-identity/
```

### 3. 检查端口占用

```bash
# 查看所有服务端口
lsof -i -P | grep LISTEN | grep -E "500[0-9]{2}|510[0-9]{2}"

# 或者
netstat -an | grep LISTEN | grep -E "500[0-9]{2}|510[0-9]{2}"
```

---

## 服务端口分配表

### IAM 模块
| 服务 | gRPC 端口 | 健康检查端口 | 说明 |
|------|----------|-------------|------|
| iam-identity | 50051 | 51051 | 身份认证 |
| iam-access | 50052 | 51052 | 访问控制 |
| iam-tenant | 50053 | 51053 | 租户管理 |

### MDM 模块
| 服务 | gRPC 端口 | 健康检查端口 | 说明 |
|------|----------|-------------|------|
| mdm-material | 50151 | 51151 | 物料主数据 |
| mdm-bp | 50152 | 51152 | 业务伙伴 |

### 财务模块
| 服务 | gRPC 端口 | 健康检查端口 | 说明 |
|------|----------|-------------|------|
| fi-gl | 50201 | 51201 | 总账 |
| fi-ap | 50202 | 51202 | 应付账款 |
| fi-ar | 50203 | 51203 | 应收账款 |
| fi-co | 50204 | 51204 | 成本控制 |
| fi-coa | 50205 | 51205 | 会计科目表 |
| fi-tr | 50206 | 51206 | 资金管理 |

### 采购模块
| 服务 | gRPC 端口 | 健康检查端口 | 说明 |
|------|----------|-------------|------|
| pm-po | 50301 | 51301 | 采购订单 |
| pm-iv | 50302 | 51302 | 发票验证 |
| pm-sa | 50303 | 51303 | 供应商协议 |
| pm-se | 50304 | 51304 | 供应商评估 |
| pm-vs | 50305 | 51305 | 供应商选择 |
| pm-ct | 50306 | 51306 | 合同管理 |

**... 其他模块端口见 `.claude/protos/PORT_ALLOCATION.md`**

---

## 常见问题

### Q1: 端口冲突怎么办？

```bash
# 查找占用端口的进程
lsof -i :50051

# 杀死进程
kill <PID>

# 或者修改服务配置
vim services/iam-identity/config/default.toml
# 修改 [server] port = 50051
```

### Q2: 服务启动失败

**检查清单：**

1. ✅ 基础设施服务是否运行？
   ```bash
   # PostgreSQL
   psql -U postgres -c "SELECT 1"
   
   # Redis
   redis-cli ping
   
   # etcd
   etcdctl version
   ```

2. ✅ 数据库迁移是否完成？
   ```bash
   ./scripts/migrate-database.sh <服务名> info
   ```

3. ✅ 环境变量是否正确？
   ```bash
   env | grep VAULT  # 应该没有输出
   ```

4. ✅ 端口是否被占用？
   ```bash
   lsof -i :<端口号>
   ```

### Q3: 服务读取了错误的配置

**症状：**
```
app_name=iam-tenant  # 但你运行的是 mdm-material
```

**原因：**
- 环境中配置了 Vault，但 Vault 配置不完整

**解决：**
```bash
# 禁用 Vault
vim ~/.zshrc
# 注释掉：
# export VAULT_ADDR=...
# export VAULT_TOKEN=...

source ~/.zshrc
```

### Q4: 需要启动所有 40+ 个服务吗？

**不需要！**

根据你的开发任务，只启动相关服务：

**示例 1：开发采购功能**
```bash
# 只需要启动：
1. IAM 核心服务（3 个）
2. MDM 服务（2 个）
3. 采购服务（你正在开发的）
```

**示例 2：开发财务功能**
```bash
# 只需要启动：
1. IAM 核心服务（3 个）
2. MDM 服务（2 个）
3. 财务服务（你正在开发的）
```

---

## 快速启动脚本

### 创建启动脚本

```bash
# 创建 start-core-services.sh
cat > start-core-services.sh << 'EOF'
#!/bin/bash
# 启动核心服务

echo "🚀 Starting core services..."

# 启动 IAM 服务
tmux new-session -d -s erp-core
tmux send-keys -t erp-core "cargo run -p iam-identity" C-m
tmux split-window -t erp-core -h
tmux send-keys -t erp-core "cargo run -p iam-tenant" C-m
tmux split-window -t erp-core -v
tmux send-keys -t erp-core "cargo run -p iam-access" C-m

echo "✅ Core services started in tmux session 'erp-core'"
echo "   Attach: tmux attach -t erp-core"
echo "   Detach: Ctrl+B, then D"
EOF

chmod +x start-core-services.sh
```

### 使用 tmux 管理多个服务

```bash
# 启动核心服务
./start-core-services.sh

# 查看会话
tmux ls

# 连接到会话
tmux attach -t erp-core

# 在 tmux 中切换窗格
# Ctrl+B, 然后按方向键

# 退出 tmux（不关闭服务）
# Ctrl+B, 然后按 D
```

---

## 总结

### 最小启动步骤

```bash
# 1. 配置环境
cp .env.local.example .env.local
vim ~/.zshrc  # 注释掉 Vault 配置
source ~/.zshrc

# 2. 初始化数据库
./migrate-all.sh

# 3. 启动核心服务
cargo run -p iam-identity  # 终端 1
cargo run -p iam-tenant    # 终端 2
cargo run -p iam-access    # 终端 3

# 4. 启动你需要的业务服务
cargo run -p mdm-material  # 终端 4
cargo run -p pm-po         # 终端 5
# ... 按需启动
```

### 关键点

1. ✅ **禁用 Vault**（开发环境不需要）
2. ✅ **先启动 IAM 核心服务**（其他服务依赖它）
3. ✅ **按需启动业务服务**（不需要全部启动）
4. ✅ **检查健康状态**（curl localhost:5xxxx/health）

### 下一步

- 阅读 [API 文档](./API_GUIDE.md)
- 了解 [开发规范](../.claude/skills/rust-coding-standards.md)
- 查看 [架构设计](./ARCHITECTURE.md)

---

**欢迎加入团队！有问题随时问。** 🎉
