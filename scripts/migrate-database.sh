#!/bin/bash
# 数据库迁移脚本
# 支持从 Vault 或环境变量读取数据库连接

set -e

SERVICE_NAME=${1:-""}
OPERATION=${2:-"run"}  # run, revert, info

if [ -z "$SERVICE_NAME" ]; then
    echo "Usage: $0 <service-name> [operation]"
    echo "Example: $0 mdm-material run"
    echo "Operations: run, revert, info"
    exit 1
fi

SERVICE_DIR="services/$SERVICE_NAME"

if [ ! -d "$SERVICE_DIR" ]; then
    echo "❌ Service not found: $SERVICE_NAME"
    exit 1
fi

echo "🔧 Running database migration for: $SERVICE_NAME"

# ============================================================
# 方案 1：从环境变量读取（优先级最高）
# ============================================================
if [ -n "$DATABASE_URL" ]; then
    echo "✅ Using DATABASE_URL from environment"
    DB_URL="$DATABASE_URL"

# ============================================================
# 方案 2：从 Vault 读取
# ============================================================
elif [ -n "$VAULT_ADDR" ] && [ -n "$VAULT_TOKEN" ]; then
    echo "🔐 Reading database URL from Vault..."
    
    # 检测环境
    ENV=${APP_ENV:-"local"}
    
    # 从 Vault 读取
    DB_URL=$(vault kv get -field=url "services/$ENV/$SERVICE_NAME/database" 2>/dev/null)
    
    if [ -z "$DB_URL" ]; then
        echo "❌ Failed to read database URL from Vault"
        echo "   Path: services/$ENV/$SERVICE_NAME/database"
        echo ""
        echo "💡 Fallback options:"
        echo "   1. Set DATABASE_URL environment variable"
        echo "   2. Configure Vault: vault kv put services/$ENV/$SERVICE_NAME/database url=..."
        exit 1
    fi
    
    echo "✅ Database URL loaded from Vault"

# ============================================================
# 方案 3：从本地配置文件读取（新的三层配置系统）
# ============================================================
else
    echo "📄 Reading database URL from local config..."
    
    # 优先从 config/local.toml 读取，如果不存在则从 config/shared.toml 读取
    CONFIG_FILE="config/local.toml"
    if [ ! -f "$CONFIG_FILE" ]; then
        CONFIG_FILE="config/shared.toml"
    fi
    
    if [ ! -f "$CONFIG_FILE" ]; then
        echo "❌ Config file not found: $CONFIG_FILE"
        echo "   Expected: config/local.toml or config/shared.toml"
        exit 1
    fi
    
    # 使用 grep 和 sed 提取 database.url（只取第一个匹配）
    DB_URL=$(grep -A 5 '^\[database\]' "$CONFIG_FILE" | grep '^url' | head -n 1 | sed 's/url = "\(.*\)"/\1/')
    
    if [ -z "$DB_URL" ]; then
        echo "❌ Failed to read database URL from config file: $CONFIG_FILE"
        exit 1
    fi
    
    echo "✅ Database URL loaded from: $CONFIG_FILE"
fi

# ============================================================
# 执行迁移
# ============================================================
echo ""
echo "📊 Migration info:"
echo "   Service: $SERVICE_NAME"
echo "   Database: ${DB_URL%%\?*}"  # 隐藏密码
echo "   Operation: $OPERATION"
echo ""

cd "$SERVICE_DIR"

case "$OPERATION" in
    run)
        echo "🚀 Running migrations..."
        sqlx migrate run --database-url "$DB_URL"
        echo "✅ Migrations completed"
        ;;
    revert)
        echo "⏪ Reverting last migration..."
        sqlx migrate revert --database-url "$DB_URL"
        echo "✅ Migration reverted"
        ;;
    info)
        echo "📋 Migration status:"
        sqlx migrate info --database-url "$DB_URL"
        ;;
    *)
        echo "❌ Unknown operation: $OPERATION"
        echo "Valid operations: run, revert, info"
        exit 1
        ;;
esac

echo ""
echo "🎉 Done!"
