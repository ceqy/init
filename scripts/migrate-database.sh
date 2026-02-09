#!/bin/bash

# 统一数据库迁移脚本
# 通过运行服务的迁移测试来执行数据库迁移

set -e

# 颜色定义
RED='\033[0;31m'
GREEN='\033[0;32m'
BLUE='\033[0;34m'
NC='\033[0m'

print_info() {
    echo -e "${GREEN}[INFO]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

print_step() {
    echo -e "${BLUE}[STEP]${NC} $1"
}

# 显示使用说明
show_usage() {
    cat << EOF
使用方法: $0 <service-name>

示例:
  $0 iam-tenant    # 运行 iam-tenant 服务的迁移
  $0 iam-identity  # 运行 iam-identity 服务的迁移

说明:
  此脚本通过运行服务的迁移测试来执行数据库迁移。
  测试会自动使用项目的配置系统（crates/config + crates/adapters/vault）
  从 Vault 获取数据库配置。
  
前置条件:
  1. 已配置 .env.local 文件（Vault 凭证）

EOF
}

# 检查参数
if [ $# -eq 0 ]; then
    print_error "缺少服务名称参数"
    echo ""
    show_usage
    exit 1
fi

SERVICE_NAME=$1
SERVICE_PATH="services/$SERVICE_NAME"

# 检查服务目录是否存在
if [ ! -d "$SERVICE_PATH" ]; then
    print_error "服务目录不存在: $SERVICE_PATH"
    exit 1
fi

# 加载 .env.local 文件
if [ -f .env.local ]; then
    set -a
    source .env.local
    set +a
fi

# 运行迁移测试
if cargo test --test migration_test --manifest-path "$SERVICE_PATH/Cargo.toml" -- --nocapture --ignored; then
    exit 0
else
    print_error "迁移失败"
    exit 1
fi
