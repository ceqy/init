# ERP 项目快速开始指南

## 新开发者上手（5 分钟）

### 1. 克隆项目
```bash
git clone <repository-url>
cd init
```

### 2. 安装依赖
```bash
# 安装 Rust（如果还没有）
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 安装 sqlx-cli（数据库迁移工具）
cargo install sqlx-cli --no-default-features --features postgres
```

### 3. 配置环境
```bash
# 复制环境配置文件
cp .env.local.example .env.local

# 编辑 .env.local，设置数据库连接
# DATABASE_URL=postgresql://user:password@host:port/database
```

### 4. 运行数据库迁移
```bash
# 为 iam-identity 服务运行迁移
./scripts/migrate-database.sh iam-identity
```

### 5. 启动服务
```bash
# 启动 IAM Identity 服务
cargo run -p iam-identity

# 或启动其他服务
cargo run -p mdm-material
```

## 配置管理

### 配置文件位置
```
config/
├── shared.toml              # 所有服务共享（数据库、Redis 等）
├── local.toml               # 本地开发环境
├── development.toml         # 开发服务器环境
├── staging.toml             # 预发布环境
├── production.toml          # 生产环境
└── services/
    ├── iam-identity.toml    # 服务特定配置
    └── ...
```

### 配置优先级（从低到高）
1. `config/shared.toml` - 基础配置
2. `config/{env}.toml` - 环境配置
3. `config/services/{service}.toml` - 服务配置
4. 环境变量 - 最高优先级

### 切换环境
```bash
# 本地开发（默认）
cargo run -p iam-identity

# 连接到开发服务器
APP_ENV=development cargo run -p iam-identity

# 预发布环境
APP_ENV=staging cargo run -p iam-identity

# 生产环境
APP_ENV=production cargo run -p iam-identity
```

### 临时覆盖配置
```bash
# 覆盖数据库连接池大小
APP_DATABASE__MAX_CONNECTIONS=20 cargo run -p iam-identity

# 覆盖日志级别
APP_TELEMETRY__LOG_LEVEL=trace cargo run -p iam-identity
```

## 服务启动顺序

### 核心服务（必须先启动）
1. **iam-identity** (端口 50051) - 身份认证
2. **iam-access** (端口 50052) - 访问控制
3. **iam-tenant** (端口 50053) - 租户管理

### 主数据服务
4. **mdm-material** (端口 50151) - 物料主数据
5. **mdm-bp** (端口 50152) - 业务伙伴主数据

### 业务服务
根据需要启动其他业务服务...

## 开发工作流

### 创建新服务
```bash
# 1. 生成服务配置
./scripts/gen-all-service-configs.sh

# 2. 创建服务目录结构
# 参考 services/mdm-material 的结构

# 3. 在 main.rs 中使用 bootstrap
run_server("config", "service-name", |infra, server| async move {
    // 服务实现
}).await
```

### 修改共享配置
```bash
# 编辑共享配置（影响所有服务）
vim config/shared.toml

# 编辑环境配置
vim config/local.toml
vim config/development.toml
```

### 修改服务配置
```bash
# 只修改特定服务的配置
vim config/services/iam-identity.toml
```

### 数据库迁移
```bash
# 创建新迁移
sqlx migrate add -r create_users_table

# 运行迁移
./scripts/migrate-database.sh iam-identity

# 回滚迁移
sqlx migrate revert --source services/iam-identity/migrations
```

## 常用命令

### 编译检查
```bash
# 检查所有代码
cargo check --workspace

# 检查特定服务
cargo check -p iam-identity
```

### 运行测试
```bash
# 运行所有测试
cargo test --workspace

# 运行特定服务测试
cargo test -p iam-identity
```

### 代码格式化
```bash
# 格式化代码
cargo fmt --all

# 检查格式
cargo fmt --all -- --check
```

### Clippy 检查
```bash
# 运行 clippy
cargo clippy --workspace -- -D warnings
```

## 混合开发模式

### 场景：本地开发 + 远程基础设施
```bash
# 1. 配置 development.toml 指向开发服务器
# config/development.toml:
# [database]
# url = "postgres://user:pass@10.0.0.10:5432/erp"

# 2. 使用开发环境配置
APP_ENV=development cargo run -p new-service

# 3. 已完成的服务部署到开发服务器
# 本地只运行正在开发的服务
```

### 优势
- 减少本地资源消耗
- 使用真实的开发环境数据
- 团队协作更容易

## 故障排查

### 配置加载失败
```bash
# 检查配置文件是否存在
ls -la config/

# 查看配置加载日志
cargo run -p service-name 2>&1 | grep "Loading configuration"
```

### 数据库连接失败
```bash
# 测试数据库连接
psql $DATABASE_URL

# 检查数据库配置
cat config/shared.toml | grep database
```

### 端口冲突
```bash
# 检查端口占用
lsof -i :50051

# 修改服务端口
vim config/services/service-name.toml
```

### Vault 连接问题
```bash
# 开发环境不使用 Vault，注释掉 .env.local 中的 Vault 配置
vim .env.local
# 注释掉 VAULT_ADDR, VAULT_ROLE_ID, VAULT_SECRET_ID
```

## 健康检查

每个服务启动后会在 `gRPC端口 + 1000` 上提供健康检查：

```bash
# IAM Identity (gRPC: 50051, Health: 51051)
curl http://localhost:51051/health    # 存活检查
curl http://localhost:51051/ready     # 就绪检查
curl http://localhost:51051/metrics   # Prometheus metrics
```

## 有用的资源

### 文档
- `README.md` - 项目总览
- `README_CONFIG.md` - 配置快速参考
- `docs/ONBOARDING_GUIDE.md` - 详细上手指南
- `docs/CONFIG_FINAL.md` - 配置方案说明
- `docs/DATABASE_MIGRATION_GUIDE.md` - 数据库迁移指南

### 脚本
- `scripts/gen-all-service-configs.sh` - 生成服务配置
- `scripts/migrate-database.sh` - 数据库迁移
- `scripts/migrate-service-config.sh` - 迁移服务配置
- `scripts/check-config.sh` - 验证配置

### 技能指南（.kiro/steering/）
- `cuba-service-scaffold.md` - 创建新服务
- `cuba-aggregate-builder.md` - 创建聚合根
- `cuba-repository-impl.md` - 实现仓储
- `cuba-cqrs-generator.md` - 生成 CQRS 代码
- `cuba-proto-designer.md` - 设计 Proto 文件

## 获取帮助

### 遇到问题？
1. 查看 `docs/LESSONS_LEARNED.md` - 常见问题和解决方案
2. 查看 `docs/ONBOARDING_GUIDE.md` - 详细的上手指南
3. 检查服务日志 - 查看错误信息
4. 联系团队成员

### 贡献代码
1. 遵循 `.kiro/steering/cuba-coding-standards.md`
2. 运行测试和 clippy
3. 提交前格式化代码
4. 编写清晰的提交信息

## 下一步

- 阅读 `docs/ONBOARDING_GUIDE.md` 了解详细信息
- 查看 `services/mdm-material` 作为参考实现
- 尝试创建一个简单的服务
- 熟悉 DDD 和 CQRS 模式

祝开发愉快！🚀
