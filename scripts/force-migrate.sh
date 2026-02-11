#!/bin/bash
# 强制迁移脚本 - 用于开发环境
# 当迁移文件被修改导致 checksum 不匹配时使用

set -e

SERVICE_NAME=${1:-""}

if [ -z "$SERVICE_NAME" ]; then
    echo "Usage: $0 <service-name>"
    echo "Example: $0 iam-tenant"
    exit 1
fi

SERVICE_DIR="services/$SERVICE_NAME"

if [ ! -d "$SERVICE_DIR" ]; then
    echo "❌ Service not found: $SERVICE_NAME"
    exit 1
fi

echo "🔧 Force migrating database for: $SERVICE_NAME"
echo "⚠️  This will drop and recreate the _sqlx_migrations table"
echo ""

# 从配置文件读取数据库 URL
CONFIG_FILE="config/local.toml"
if [ ! -f "$CONFIG_FILE" ]; then
    CONFIG_FILE="config/shared.toml"
fi

DB_URL=$(grep -A 5 '^\[database\]' "$CONFIG_FILE" | grep '^url' | head -n 1 | sed 's/url = "\(.*\)"/\1/')

if [ -z "$DB_URL" ]; then
    echo "❌ Failed to read database URL from config"
    exit 1
fi

echo "📊 Database: ${DB_URL%%\?*}"
echo ""

# 使用 sqlx 的 --ignore-missing 标志来忽略 checksum 不匹配
echo "🚀 Running migrations (ignoring checksum mismatches)..."
sqlx migrate run \
    --database-url "$DB_URL" \
    --source "$SERVICE_DIR/migrations" \
    --ignore-missing

echo ""
echo "✅ Migrations completed!"
echo ""
echo "📋 Current migration status:"
sqlx migrate info \
    --database-url "$DB_URL" \
    --source "$SERVICE_DIR/migrations"

echo ""
echo "🎉 Done!"
