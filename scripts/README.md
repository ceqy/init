# 项目脚本说明

本目录包含项目的统一管理脚本，所有脚本都遵循相同的配置管理模式。

## 配置管理原则

所有脚本都使用统一的配置获取方式：

1. **从 `.env.local` 加载 Vault 凭证**
2. **使用 Vault CLI 获取配置**（如果可用）
3. **如果 Vault 不可用，使用默认值或提示用户**

这确保了：
- ✅ 配置集中管理（Vault）
- ✅ 本地开发友好（默认值）
- ✅ 安全性（不在代码中硬编码）
- ✅ 一致性（所有脚本使用相同的方式）

## 可用脚本

### 1. migrate-database.sh

**用途**: 运行数据库迁移

**使用方法**:
```bash
./scripts/migrate-database.sh <service-name>

# 示例
./scripts/migrate-database.sh iam-tenant
./scripts/migrate-database.sh iam-identity
```

**功能**:
- 从 Vault 获取数据库配置
- 运行指定服务的所有待执行迁移
- 显示详细的执行日志

**前置条件**:
- 已安装 `sqlx-cli`: `cargo install sqlx-cli --no-default-features --features postgres`
- 已配置 `.env.local` 中的 Vault 凭证（或设置 `DATABASE_URL` 环境变量）

### 2. init-super-admin.sh

**用途**: 初始化超级管理员租户

**使用方法**:
```bash
./scripts/init-super-admin.sh
```

**功能**:
- 从 Vault 获取数据库配置
- 运行 `init-super-admin` 工具
- 创建并激活超级管理员租户

**前置条件**:
- 数据库迁移已完成
- 已配置 `.env.local` 中的 Vault 凭证（或设置 `DATABASE_URL` 环境变量）

### 3. check-secrets.sh

**用途**: 检查代码中是否有敏感信息泄露

**使用方法**:
```bash
./scripts/check-secrets.sh
```

### 4. setup-git-hooks.sh

**用途**: 设置 Git hooks

**使用方法**:
```bash
./scripts/setup-git-hooks.sh
```

## 配置文件

### .env.local (项目根目录)

统一的配置文件，包含 Vault 凭证：

```bash
# Vault 配置
VAULT_ADDR=http://10.0.0.10:10018
VAULT_ROLE_ID=your-role-id
VAULT_SECRET_ID=your-secret-id

# Vault 路径
VAULT_DB_PATH=secret/data/infra/database/postgresql
VAULT_REDIS_PATH=secret/data/infra/database/redis
```

**重要**: 此文件在 `.gitignore` 中，不会提交到 Git。

## 脚本开发规范

如果你需要创建新的脚本，请遵循以下规范：

### 1. 配置获取模式

```bash
# 加载 .env.local
if [ -f .env.local ]; then
    set -a
    source .env.local
    set +a
fi

# 尝试从 Vault 获取配置
if [ -z "$CONFIG_VALUE" ]; then
    if command -v vault &> /dev/null; then
        VAULT_TOKEN=$(vault write -field=token auth/approle/login \
            role_id="$VAULT_ROLE_ID" \
            secret_id="$VAULT_SECRET_ID" 2>/dev/null)
        
        if [ -n "$VAULT_TOKEN" ]; then
            export VAULT_TOKEN
            CONFIG_VALUE=$(vault kv get -field=key "$VAULT_PATH" 2>/dev/null || echo "")
        fi
    fi
fi

# 使用默认值或提示用户
if [ -z "$CONFIG_VALUE" ]; then
    CONFIG_VALUE="default-value"
    # 或提示用户输入
fi
```

### 2. 日志输出

使用统一的日志函数：

```bash
print_info() {
    echo -e "${GREEN}[INFO]${NC} $1"
}

print_warn() {
    echo -e "${YELLOW}[WARN]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

print_step() {
    echo -e "${BLUE}[STEP]${NC} $1"
}
```

### 3. 错误处理

```bash
set -e  # 遇到错误立即退出

# 关键操作后检查结果
if command; then
    print_info "成功"
else
    print_error "失败"
    exit 1
fi
```

## 常见问题

### Q: 脚本报错 "vault: command not found"

**解决方案**:
```bash
# macOS
brew install vault

# Linux
# 参考: https://developer.hashicorp.com/vault/downloads
```

### Q: 脚本报错 "无法从 Vault 获取配置"

**解决方案**:
1. 检查 Vault 服务器是否可访问: `vault status`
2. 检查 `.env.local` 中的凭证是否正确
3. 检查 Vault 中是否存在配置: `vault kv get secret/infra/database/postgresql`
4. 或直接设置环境变量: `export DATABASE_URL="..."`

### Q: 如何在 CI/CD 中使用这些脚本？

**建议**:
- 在 CI/CD 环境中设置环境变量（不使用 `.env.local`）
- 或使用 Vault 的 CI/CD 集成
- 脚本会自动检测并使用环境变量

## 贡献指南

创建新脚本时：
1. 遵循上述配置获取模式
2. 添加详细的使用说明
3. 更新本 README
4. 添加错误处理和日志输出
5. 测试在不同环境下的行为（有 Vault / 无 Vault / 使用环境变量）
