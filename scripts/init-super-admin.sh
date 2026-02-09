#!/bin/bash

# 超级管理员租户初始化脚本
# 从 Vault 获取数据库配置并初始化超级管理员

set -e

# 颜色定义
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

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

echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "  超级管理员租户初始化"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""

# 获取环境前缀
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

# 构建带环境前缀的 Vault 路径
build_env_path() {
    local base_path=$1
    local env_prefix=$(get_env_prefix)
    echo "secret/data/${env_prefix}/${base_path}"
}

# 加载 .env.local 文件
if [ -f .env.local ]; then
    print_step "加载 .env.local 配置..."
    set -a
    source .env.local
    set +a
    print_info "配置已加载"
    print_info "环境: ${APP_ENV:-development} ($(get_env_prefix))"
else
    print_warn ".env.local 文件不存在"
fi

# 获取数据库 URL
if [ -z "$DATABASE_URL" ]; then
    print_step "尝试从 Vault 获取数据库配置..."
    
    # 检查 Vault 环境变量
    if [ -z "$VAULT_ADDR" ] || [ -z "$VAULT_ROLE_ID" ] || [ -z "$VAULT_SECRET_ID" ]; then
        print_warn "Vault 环境变量未配置，跳过 Vault"
    elif command -v vault &> /dev/null; then
        print_info "使用 vault CLI 获取配置..."
        
        # 登录 Vault
        VAULT_TOKEN=$(vault write -field=token auth/approle/login \
            role_id="$VAULT_ROLE_ID" \
            secret_id="$VAULT_SECRET_ID" 2>/dev/null)
        
        if [ -n "$VAULT_TOKEN" ]; then
            export VAULT_TOKEN
            
            # 获取数据库配置 - 使用环境感知的路径
            # 如果设置了 VAULT_DB_PATH，使用它；否则使用默认的环境感知路径
            if [ -n "$VAULT_DB_PATH" ]; then
                DB_PATH="$VAULT_DB_PATH"
            else
                DB_PATH=$(build_env_path "infra/database/postgresql")
            fi
            
            print_info "Vault 路径: $DB_PATH"
            DATABASE_URL=$(vault kv get -field=url "$DB_PATH" 2>/dev/null || echo "")
            
            if [ -n "$DATABASE_URL" ]; then
                print_info "✅ 数据库配置已从 Vault 获取"
            else
                print_warn "Vault 中未找到数据库配置"
            fi
        else
            print_warn "Vault 登录失败"
        fi
    else
        print_warn "vault CLI 未安装"
    fi
fi

# 如果还是没有 DATABASE_URL，使用默认值或提示用户
if [ -z "$DATABASE_URL" ]; then
    print_warn "未找到 DATABASE_URL 配置"
    print_info "使用默认数据库连接..."
    
    # 默认连接字符串
    DATABASE_URL="postgresql://cuba:cuba@localhost:5432/cuba"
    
    print_info "默认连接: postgresql://cuba:***@localhost:5432/cuba"
    print_warn "如需使用其他数据库，请设置 DATABASE_URL 环境变量"
    echo ""
    read -p "是否使用默认连接？[Y/n] " -n 1 -r
    echo
    if [[ ! $REPLY =~ ^[Yy]$ ]] && [[ ! -z $REPLY ]]; then
        print_error "已取消"
        exit 1
    fi
else
    print_info "使用配置的 DATABASE_URL"
fi

# 显示数据库信息（隐藏密码）
DB_INFO=$(echo "$DATABASE_URL" | sed 's/:\/\/[^:]*:[^@]*@/:\/\/***:***@/')
print_info "数据库: $DB_INFO"

# 导出 DATABASE_URL 供 Rust 程序使用
export DATABASE_URL

# 运行初始化工具
print_step "运行超级管理员初始化..."
echo ""

if cargo run --bin init-super-admin --manifest-path services/iam-tenant/Cargo.toml; then
    echo ""
    print_info "✅ 超级管理员初始化成功"
else
    echo ""
    print_error "❌ 初始化失败"
    exit 1
fi

echo ""
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
print_info "初始化完成！"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
