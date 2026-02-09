#!/bin/bash
# etcd 服务配置初始化脚本
#
# 用法:
#   ./scripts/init-etcd-config.sh [环境]
#
# 环境: dev (默认), staging, prod

set -e

ENV=${1:-dev}
ETCD_ENDPOINT=${ETCD_ENDPOINT:-http://localhost:2379}

echo "Initializing etcd configuration for environment: $ENV"
echo "etcd endpoint: $ETCD_ENDPOINT"

# 检查 etcdctl 是否可用
if ! command -v etcdctl &> /dev/null; then
    echo "Error: etcdctl not found. Please install etcd."
    exit 1
fi

# 设置 etcdctl 环境变量
export ETCDCTL_API=3
export ETCDCTL_ENDPOINTS=$ETCD_ENDPOINT

# 创建服务配置前缀
CONFIG_PREFIX="/config/$ENV"

echo ""
echo "Creating service configurations..."

# iam-access 配置
echo "  - iam-access"
etcdctl put "$CONFIG_PREFIX/iam-access/server/host" "0.0.0.0"
etcdctl put "$CONFIG_PREFIX/iam-access/server/port" "50051"

# iam-tenant 配置
echo "  - iam-tenant"
etcdctl put "$CONFIG_PREFIX/iam-tenant/server/host" "0.0.0.0"
etcdctl put "$CONFIG_PREFIX/iam-tenant/server/port" "50053"

# iam-identity 配置
echo "  - iam-identity"
etcdctl put "$CONFIG_PREFIX/iam-identity/server/host" "0.0.0.0"
etcdctl put "$CONFIG_PREFIX/iam-identity/server/port" "50052"

# gateway 配置
echo "  - gateway"
etcdctl put "$CONFIG_PREFIX/gateway/server/host" "0.0.0.0"
etcdctl put "$CONFIG_PREFIX/gateway/server/port" "8080"

echo ""
echo "Configuration initialized successfully!"
echo ""
echo "To verify, run:"
echo "  etcdctl get --prefix $CONFIG_PREFIX"
echo ""
echo "Service registration will happen automatically when services start."
echo "Services will register at: /services/{service-name}/instances/{instance-id}"
