#!/bin/bash
# 配置检查脚本 - 诊断配置问题

echo "🔍 ERP 配置检查工具"
echo "===================="
echo ""

# 检查 Vault 环境变量
echo "📋 检查 Vault 配置..."
VAULT_VARS=$(env | grep -E "^VAULT_" || true)

if [ -z "$VAULT_VARS" ]; then
    echo "✅ 没有 Vault 环境变量（推荐开发环境）"
    echo "   配置源：本地配置文件"
    CONFIG_SOURCE="local"
else
    echo "⚠️  检测到 Vault 环境变量："
    echo "$VAULT_VARS" | sed 's/^/   /'
    echo ""
    echo "   配置源：Vault"
    echo "   如果这不是你想要的，请禁用 Vault："
    echo "   1. vim ~/.zshrc"
    echo "   2. 注释掉 VAULT_* 变量"
    echo "   3. source ~/.zshrc"
    CONFIG_SOURCE="vault"
fi

echo ""

# 检查 USE_VAULT 变量
echo "📋 检查 USE_VAULT 设置..."
USE_VAULT=$(env | grep "^USE_VAULT=" || true)

if [ -z "$USE_VAULT" ]; then
    echo "✅ USE_VAULT 未设置（默认行为）"
else
    echo "   USE_VAULT=$USE_VAULT"
fi

echo ""

# 检查基础设施服务
echo "📋 检查基础设施服务..."

# PostgreSQL
if psql -U postgres -c "SELECT 1" > /dev/null 2>&1; then
    echo "✅ PostgreSQL 运行中"
else
    echo "❌ PostgreSQL 未运行"
    echo "   启动: brew services start postgresql"
fi

# Redis
if redis-cli ping > /dev/null 2>&1; then
    echo "✅ Redis 运行中"
else
    echo "❌ Redis 未运行"
    echo "   启动: brew services start redis"
fi

# etcd
if etcdctl version > /dev/null 2>&1; then
    echo "✅ etcd 已安装"
    if curl -s http://localhost:2379/health > /dev/null 2>&1; then
        echo "   ✅ etcd 运行中"
    else
        echo "   ❌ etcd 未运行"
        echo "   启动: brew services start etcd"
    fi
else
    echo "⚠️  etcd 未安装"
    echo "   安装: brew install etcd"
fi

echo ""

# 检查示例服务配置
echo "📋 检查服务配置文件..."

SERVICES=("iam-identity" "iam-tenant" "mdm-material")

for service in "${SERVICES[@]}"; do
    CONFIG_FILE="services/$service/config/default.toml"
    if [ -f "$CONFIG_FILE" ]; then
        APP_NAME=$(grep "^app_name" "$CONFIG_FILE" | cut -d'"' -f2)
        PORT=$(grep "^port" "$CONFIG_FILE" | grep -v "#" | awk '{print $3}')
        echo "✅ $service"
        echo "   配置文件: $CONFIG_FILE"
        echo "   app_name: $APP_NAME"
        echo "   port: $PORT"
    else
        echo "❌ $service 配置文件不存在"
    fi
done

echo ""

# 检查端口占用
echo "📋 检查端口占用..."

PORTS=(50051 50052 50053 50151)

for port in "${PORTS[@]}"; do
    if lsof -i :$port > /dev/null 2>&1; then
        PROCESS=$(lsof -i :$port | grep LISTEN | awk '{print $1}' | head -1)
        echo "⚠️  端口 $port 已被占用 (进程: $PROCESS)"
    else
        echo "✅ 端口 $port 可用"
    fi
done

echo ""

# 总结和建议
echo "📊 总结"
echo "========"

if [ "$CONFIG_SOURCE" = "local" ]; then
    echo "✅ 配置状态：正常"
    echo "   配置源：本地配置文件"
    echo "   可以直接运行服务："
    echo "   cargo run -p mdm-material"
else
    echo "⚠️  配置状态：使用 Vault"
    echo "   配置源：Vault"
    echo ""
    echo "   如果你想使用本地配置文件："
    echo "   1. vim ~/.zshrc"
    echo "   2. 注释掉以下行："
    echo "      # export VAULT_ADDR=..."
    echo "      # export VAULT_TOKEN=..."
    echo "   3. source ~/.zshrc"
    echo "   4. 重新运行此脚本验证"
fi

echo ""
echo "📚 相关文档："
echo "   - 新人上手: docs/ONBOARDING_GUIDE.md"
echo "   - 配置说明: README_CONFIG.md"
echo "   - 经验教训: docs/LESSONS_LEARNED.md"
echo ""
