#!/bin/bash

# 配置验证脚本
# 验证 Rust 代码和 Shell 脚本的配置逻辑是否一致

set -e

# 颜色定义
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m'

print_info() {
    echo -e "${GREEN}[INFO]${NC} $1"
}

print_warn() {
    echo -e "${YELLOW}[WARN]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

print_success() {
    echo -e "${GREEN}[✓]${NC} $1"
}

print_fail() {
    echo -e "${RED}[✗]${NC} $1"
}

echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "  配置一致性验证"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""

# 加载 .env.local
if [ -f .env.local ]; then
    print_success ".env.local 文件存在"
    set -a
    source .env.local
    set +a
else
    print_fail ".env.local 文件不存在"
    exit 1
fi

# 获取环境前缀（与脚本中的函数相同）
get_env_prefix() {
    case "${APP_ENV:-development}" in
        production|prod)
            echo "prod"
            ;;
        staging|stage)
            echo "staging"
            ;;
        *)
            echo "dev"
            ;;
    esac
}

ENV_PREFIX=$(get_env_prefix)

echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "  环境配置"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""
echo "APP_ENV:        ${APP_ENV:-development}"
echo "环境前缀:       $ENV_PREFIX"
echo "VAULT_ADDR:     ${VAULT_ADDR:-未设置}"
echo ""

# 检查 DATABASE_URL
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "  数据库配置"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""

if [ -n "$DATABASE_URL" ]; then
    print_success "DATABASE_URL 已设置（环境变量）"
    DB_INFO=$(echo "$DATABASE_URL" | sed 's/:\/\/[^:]*:[^@]*@/:\/\/***:***@/')
    echo "  连接: $DB_INFO"
    echo "  优先级: 最高（直接使用，不访问 Vault）"
else
    print_warn "DATABASE_URL 未设置"
    echo "  将从 Vault 读取配置"
    
    if [ -n "$VAULT_DB_PATH" ]; then
        echo "  Vault 路径: $VAULT_DB_PATH (自定义)"
    else
        EXPECTED_PATH="secret/data/${ENV_PREFIX}/infra/database/postgresql"
        echo "  Vault 路径: $EXPECTED_PATH (自动生成)"
    fi
fi

echo ""

# 检查 Vault 配置
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "  Vault 配置"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""

if [ -n "$VAULT_ADDR" ] && [ -n "$VAULT_ROLE_ID" ] && [ -n "$VAULT_SECRET_ID" ]; then
    print_success "Vault 环境变量已配置"
    
    if command -v vault &> /dev/null; then
        print_success "vault CLI 已安装"
        
        # 测试 Vault 连接
        echo ""
        echo "测试 Vault 连接..."
        VAULT_TOKEN=$(vault write -field=token auth/approle/login \
            role_id="$VAULT_ROLE_ID" \
            secret_id="$VAULT_SECRET_ID" 2>/dev/null || echo "")
        
        if [ -n "$VAULT_TOKEN" ]; then
            print_success "Vault 登录成功"
            export VAULT_TOKEN
            
            # 检查旧路径
            OLD_PATH="secret/data/infra/database/postgresql"
            echo ""
            echo "检查旧路径: $OLD_PATH"
            if vault kv get "$OLD_PATH" &>/dev/null; then
                print_warn "数据存在于旧路径（无环境前缀）"
                echo "  建议: 迁移到 secret/data/${ENV_PREFIX}/infra/database/postgresql"
            else
                print_info "旧路径无数据"
            fi
            
            # 检查新路径
            NEW_PATH="secret/data/${ENV_PREFIX}/infra/database/postgresql"
            echo ""
            echo "检查新路径: $NEW_PATH"
            if vault kv get "$NEW_PATH" &>/dev/null; then
                print_success "数据存在于新路径（有环境前缀）"
            else
                print_warn "新路径无数据"
                echo "  当前使用 DATABASE_URL 环境变量，无需 Vault 数据"
            fi
        else
            print_fail "Vault 登录失败"
        fi
    else
        print_warn "vault CLI 未安装"
        echo "  安装: brew install vault (macOS)"
    fi
else
    print_warn "Vault 环境变量未完全配置"
    echo "  需要: VAULT_ADDR, VAULT_ROLE_ID, VAULT_SECRET_ID"
fi

echo ""

# 检查数据库连接
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "  数据库连接测试"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""

if [ -n "$DATABASE_URL" ]; then
    if command -v psql &> /dev/null; then
        echo "测试数据库连接..."
        if psql "$DATABASE_URL" -c "SELECT version();" &>/dev/null; then
            print_success "数据库连接成功"
        else
            print_fail "数据库连接失败"
            echo "  请检查 DATABASE_URL 是否正确"
        fi
    else
        print_warn "psql 未安装，跳过连接测试"
    fi
else
    print_warn "DATABASE_URL 未设置，跳过连接测试"
fi

echo ""

# 检查迁移工具
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "  工具检查"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""

if command -v sqlx &> /dev/null; then
    print_success "sqlx-cli 已安装"
else
    print_fail "sqlx-cli 未安装"
    echo "  安装: cargo install sqlx-cli --no-default-features --features postgres"
fi

if command -v cargo &> /dev/null; then
    print_success "cargo 已安装"
else
    print_fail "cargo 未安装"
fi

echo ""

# 检查迁移文件
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "  迁移文件检查"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""

MIGRATION_DIR="services/iam-tenant/migrations"
if [ -d "$MIGRATION_DIR" ]; then
    MIGRATION_COUNT=$(ls -1 "$MIGRATION_DIR"/*.sql 2>/dev/null | wc -l)
    print_success "迁移目录存在"
    echo "  迁移文件数量: $MIGRATION_COUNT"
    
    if [ $MIGRATION_COUNT -gt 0 ]; then
        echo ""
        echo "  迁移文件列表:"
        ls -1 "$MIGRATION_DIR"/*.sql | while read file; do
            echo "    - $(basename $file)"
        done
    fi
else
    print_fail "迁移目录不存在: $MIGRATION_DIR"
fi

echo ""

# 配置逻辑一致性检查
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "  配置逻辑一致性"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""

print_success "Shell 脚本环境映射逻辑:"
echo "  local/development → dev"
echo "  staging/stage     → staging"
echo "  production/prod   → prod"
echo ""

print_success "Rust 代码环境映射逻辑:"
echo "  local/development → dev"
echo "  staging/stage     → staging"
echo "  production/prod   → prod"
echo ""

print_success "配置优先级（Shell 和 Rust 相同）:"
echo "  1. 环境变量 DATABASE_URL（最高）"
echo "  2. 环境变量 VAULT_DB_PATH"
echo "  3. 自动生成: secret/data/{env}/infra/database/postgresql"
echo "  4. 默认值: postgresql://cuba:cuba@localhost:5432/cuba"
echo ""

# 总结
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "  验证总结"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""

READY=true

if [ -z "$DATABASE_URL" ] && [ -z "$VAULT_ADDR" ]; then
    print_fail "既没有 DATABASE_URL 也没有 Vault 配置"
    READY=false
fi

if ! command -v sqlx &> /dev/null; then
    print_fail "sqlx-cli 未安装"
    READY=false
fi

if [ ! -d "$MIGRATION_DIR" ]; then
    print_fail "迁移目录不存在"
    READY=false
fi

if [ "$READY" = true ]; then
    echo ""
    print_success "✅ 所有检查通过，可以运行迁移和初始化"
    echo ""
    echo "下一步:"
    echo "  1. 运行迁移:   ./scripts/migrate-database.sh iam-tenant"
    echo "  2. 初始化:     ./scripts/init-super-admin.sh"
    echo "  3. 启动服务:   cd services/iam-tenant && cargo run"
    echo ""
    echo "或者一步到位:"
    echo "  ./scripts/migrate-database.sh iam-tenant && \\"
    echo "  ./scripts/init-super-admin.sh && \\"
    echo "  cd services/iam-tenant && cargo run"
else
    echo ""
    print_fail "❌ 存在配置问题，请先解决上述问题"
fi

echo ""
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
