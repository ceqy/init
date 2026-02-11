#!/bin/bash
# 为 mdm-material 初始化 Vault 配置

set -e

export VAULT_ADDR=http://10.0.0.10:10018
export VAULT_TOKEN=hvs.OSxa4OuU0csXEXVsvnjCprJb

echo "🔧 Configuring mdm-material in Vault..."

# 应用配置
vault kv put services/local/mdm-material/app \
    app_name=mdm-material \
    app_env=local

# 服务器配置
vault kv put services/local/mdm-material/server \
    host=127.0.0.1 \
    port=50151

# 数据库配置
vault kv put services/local/mdm-material/database \
    url=postgres://postgres:postgres@localhost:5432/erp \
    max_connections=20

# Redis 配置
vault kv put services/local/mdm-material/redis \
    url=redis://localhost:6379

# JWT 配置
vault kv put services/local/mdm-material/jwt \
    secret=dev-jwt-secret-change-in-production \
    expires_in=3600 \
    refresh_expires_in=604800

# Telemetry 配置
vault kv put services/local/mdm-material/telemetry \
    log_level=debug

echo "✅ mdm-material configured in Vault!"
echo ""
echo "验证配置："
echo "  vault kv get services/local/mdm-material/app"
echo ""
echo "现在可以运行："
echo "  cargo run -p mdm-material"
