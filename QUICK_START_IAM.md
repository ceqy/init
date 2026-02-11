# IAM 服务快速启动指南

## 前提条件

1. **远程开发服务器** (10.0.0.10) 上的基础设施服务已启动:
   - PostgreSQL (5432)
   - Redis (6379)
   - Etcd (2379)
   - Kafka (9092)
   - Jaeger (4317)

2. **本地环境**:
   - Rust 工具链已安装
   - 项目已编译 (`cargo build --release`)

## 一键启动所有 IAM 服务

### 方式 1: 使用脚本 (推荐)
```bash
bash scripts/start-iam-services.sh
```

### 方式 2: 手动启动

#### 终端 1: iam-tenant
```bash
RUST_LOG=info ./target/release/iam-tenant
```

#### 终端 2: iam-identity
```bash
RUST_LOG=info ./target/release/iam-identity
```

#### 终端 3: iam-access
```bash
RUST_LOG=info ./target/release/iam-access
```

## 验证服务状态

### 快速验证
```bash
# 检查所有服务健康状态
curl http://localhost:51053/health  # iam-tenant
curl http://localhost:51051/health  # iam-identity
curl http://localhost:51052/health  # iam-access
```

### 完整验证
```bash
# 运行验证脚本
bash scripts/verify-iam-services.sh
bash scripts/verify-kafka-connection.sh
```

## 服务端口

| 服务 | gRPC 端口 | 健康检查端口 | Metrics 端口 |
|------|-----------|--------------|--------------|
| iam-tenant | 50053 | 51053 | 51053 |
| iam-identity | 50051 | 51051 | 51051 |
| iam-access | 50052 | 51052 | 51052 |

## 查看日志

### 实时日志
```bash
# 如果使用脚本启动,日志在各自的终端窗口
# 如果使用 systemd,使用:
journalctl -u iam-tenant -f
journalctl -u iam-identity -f
journalctl -u iam-access -f
```

### 检查 Kafka 连接
```bash
# 查看日志中的 Kafka 配置
grep -i "kafka" /path/to/log
```

## 停止服务

### 方式 1: 使用脚本
```bash
bash scripts/stop-iam-services.sh
```

### 方式 2: 手动停止
```bash
# 查找进程
ps aux | grep "iam-" | grep -v grep

# 停止进程
pkill -f iam-tenant
pkill -f iam-identity
pkill -f iam-access
```

## 重新编译

### 编译所有 IAM 服务
```bash
cargo build -p iam-tenant -p iam-identity -p iam-access --release
```

### 编译单个服务
```bash
cargo build -p iam-tenant --release
cargo build -p iam-identity --release
cargo build -p iam-access --release
```

## 常见问题

### Q: 服务启动失败,提示 "Address already in use"
**A**: 端口被占用,停止旧进程:
```bash
lsof -ti:50053 | xargs kill -9  # iam-tenant
lsof -ti:50051 | xargs kill -9  # iam-identity
lsof -ti:50052 | xargs kill -9  # iam-access
```

### Q: Kafka 连接失败
**A**: 检查 Kafka SASL 配置:
```bash
grep -A 5 "\[mq.kafka\]" config/shared.toml
```
确认包含:
- `security_protocol = "SASL_PLAINTEXT"`
- `sasl_mechanism = "PLAIN"`
- `username = "admin"`
- `password = "..."`

### Q: 数据库连接失败
**A**: 检查 PostgreSQL 配置和网络连通性:
```bash
psql -h 10.0.0.10 -U postgres -d init
```

### Q: 健康检查失败
**A**: 查看服务日志,检查依赖服务状态:
```bash
curl http://localhost:51053/ready  # 查看详细就绪状态
```

## 配置修改

### 修改配置后重启
```bash
# 1. 停止服务
bash scripts/stop-iam-services.sh

# 2. 修改配置
vim config/shared.toml  # 或其他配置文件

# 3. 重新启动
bash scripts/start-iam-services.sh
```

### 配置文件位置
- **共享配置**: `config/shared.toml`
- **环境配置**: `config/local.toml`
- **服务配置**: `config/services/iam-*.toml`

## 监控和调试

### 查看 Metrics
```bash
curl http://localhost:51053/metrics | grep -E "(postgres|redis|kafka)"
```

### 查看服务注册
```bash
# 需要 etcdctl 工具
etcdctl --endpoints=http://10.0.0.10:2379 get /services/ --prefix
```

### 查看 Jaeger 追踪
浏览器访问: http://10.0.0.10:10011

## 开发工作流

### 1. 修改代码
```bash
vim services/iam-tenant/src/...
```

### 2. 编译
```bash
cargo build -p iam-tenant --release
```

### 3. 重启服务
```bash
pkill -f iam-tenant
RUST_LOG=info ./target/release/iam-tenant
```

### 4. 验证
```bash
curl http://localhost:51053/health
```

## 更多信息

- **完整文档**: `docs/SYSTEM_STATUS_REPORT.md`
- **Kafka 配置**: `docs/KAFKA_SASL_FIX_COMPLETE.md`
- **配置系统**: `config/README.md`
- **远程服务器**: `REMOTE_SERVER_CONFIG.md`
