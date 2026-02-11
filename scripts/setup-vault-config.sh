#!/bin/bash
# Vault 配置初始化脚本
# 用途：为所有微服务在 Vault 中创建配置

set -e

VAULT_ADDR=${VAULT_ADDR:-"http://10.0.0.10:10018"}
ENV=${1:-"local"}

echo "🔧 Setting up Vault configuration for environment: $ENV"

# 服务列表
SERVICES=(
    "iam-tenant:50053"
    "iam-identity:50051"
    "iam-access:50052"
    "mdm-material:50151"
    "mdm-bp:50152"
    # 添加更多服务...
)

for service_config in "${SERVICES[@]}"; do
    IFS=':' read -r service port <<< "$service_config"
    
    echo "📝 Configuring $service (port: $port)"
    
    # 应用配置
    vault kv put services/$ENV/$service/app \
        app_name="$service" \
        app_env="$ENV"
    
    # 服务器配置
    vault kv put services/$ENV/$service/server \
        host="127.0.0.1" \
        port="$port"
    
    # 数据库配置（共享）
    vault kv put services/$ENV/$service/database \
        url="postgres://postgres:postgres@localhost:5432/erp" \
        max_connections=20
    
    # Redis 配置（共享）
    vault kv put services/$ENV/$service/redis \
        url="redis://localhost:6379"
    
    # JWT 配置（共享）
    vault kv put services/$ENV/$service/jwt \
        secret="dev-jwt-secret-change-in-production" \
        expires_in=3600 \
        refresh_expires_in=604800
    
    echo "✅ $service configured"
done

echo "🎉 All services configured in Vault!"
echo ""
echo "验证配置："
echo "  vault kv get services/$ENV/mdm-material/app"
